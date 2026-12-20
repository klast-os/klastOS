// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Host-side `#[cfg(test)]` unit tests for the pure `klastedit` editing core:
//! UTF-8 boundary safety, dirty-flag flipping + undo back to `saved_rev`,
//! tag left/right splitting with user-scratchpad preservation, `working_dir()`,
//! snarf round-trips across windows/zones, undo grouping, and disk-stamp detection.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use super::tag::{build_tag_text, BufferKind, CLEAN_SQUARE, DIRTY_SQUARE};
use super::{
    Buffer, EditCommand, EditorManager, FocusZone, SnarfBuffer, TagBar, TextField, disk_stamp,
    fnv1a64,
};

// ============================================================================
// 1. Gap buffer / TextField: UTF-8 boundary safety (never panics)
// ============================================================================

#[test]
fn utf8_insert_snaps_mid_char_offsets() {
    // "héllo": bytes h(0) é(1..3) l(3) l(4) o(5)
    let mut f = TextField::with_text("héllo");
    assert_eq!(f.len(), 6);
    // Byte 2 is the middle of 'é' (continuation byte) -> snapped down to 1.
    f.insert(2, "X");
    assert_eq!(f.text(), "hXéllo");
    assert_eq!(f.dot(), (2, 2));
    // Insert beyond the end clamps to len.
    f.insert(999, "!");
    assert_eq!(f.text(), "hXéllo!");
    // Boundary positions are untouched.
    let mut g = TextField::with_text("a→b"); // a(0) →(1..4) b(4)
    g.insert(4, "Z");
    assert_eq!(g.text(), "a→Zb");
    g.insert(1, "Q");
    assert_eq!(g.text(), "aQ→Zb");
}

#[test]
fn utf8_delete_range_snaps_and_never_panics() {
    let mut f = TextField::with_text("héllo wörld");
    // [2, 5) crosses into the middle of 'é' and ends on a boundary -> [1, 5).
    let removed = f.delete_range(2, 5);
    assert_eq!(removed, "éll");
    assert_eq!(f.text(), "ho wörld");
    // Start offset lands mid-'ö' (byte 5 is a continuation byte) -> snapped to 4.
    let removed = f.delete_range(5, 9);
    assert_eq!(removed, "örld");
    assert_eq!(f.text(), "ho w");
    // Out-of-range clamps instead of panicking.
    let removed = f.delete_range(0, 999);
    assert_eq!(removed, "ho w");
    assert!(f.is_empty());
}

#[test]
fn utf8_set_text_lossy_on_invalid_bytes() {
    let mut b = Buffer::file("/x.txt");
    // 0x80 is a stray continuation byte -> U+FFFD, no panic.
    b.load_bytes(&[b'f', 0x80, b'g', 0xC3, 0x28]);
    let t = b.text();
    assert!(t.starts_with("f\u{FFFD}g"));
    assert!(core::str::from_utf8(t.as_bytes()).is_ok());
    // Editing around the replacement char stays boundary-safe.
    b.insert(1, "Z"); // right after 'f', before U+FFFD
    assert!(b.text().starts_with("fZ\u{FFFD}g"));
    let _ = b.delete_range(2, 100);
    assert!(core::str::from_utf8(b.text().as_bytes()).is_ok());
}

#[test]
fn utf8_multibyte_selection_and_text_range() {
    let mut f = TextField::with_text("a→βc"); // a(0) →(1..4) β(4..6) c(6)
    f.set_dot(1, 6);
    assert_eq!(f.text_range(f.dot().0, f.dot().1), "→β");
    // set_dot snaps mid-char offsets.
    f.set_dot(2, 5);
    assert_eq!(f.dot(), (1, 4));
}

// ============================================================================
// 2. Buffer: dirty flag across edits + undo back to saved_rev (REQ-BUF-01/03)
// ============================================================================

#[test]
fn dirty_flag_flips_on_edit_and_undo_restores_saved_rev() {
    let mut b = Buffer::file("/a.txt");
    assert_eq!(b.path(), Some("/a.txt"));
    assert!(!b.is_dirty());

    b.load_bytes(b"hello\n");
    assert!(!b.is_dirty());
    assert_eq!(b.rev(), b.saved_rev());

    b.insert(5, " world"); // one transaction
    assert!(b.is_dirty());
    assert_eq!(b.rev(), b.saved_rev() + 1);
    assert_eq!(b.text(), "hello world\n");

    // Undo restores the revision recorded before the edit -> back to saved_rev.
    assert!(b.undo());
    assert_eq!(b.rev(), b.saved_rev());
    assert!(!b.is_dirty());
    assert_eq!(b.text(), "hello\n");

    // Redo makes it dirty again.
    assert!(b.redo());
    assert!(b.is_dirty());
    assert_eq!(b.text(), "hello world\n");

    // Saving clears the dirty flag.
    b.mark_saved();
    assert!(!b.is_dirty());
    assert_eq!(b.saved_rev(), b.rev());
}

#[test]
fn directory_and_errors_buffers_are_never_dirty() {
    let mut d = Buffer::directory("/etc");
    assert_eq!(d.path(), Some("/etc/"));
    assert!(d.is_directory());
    d.load_bytes(b"foo\nbar\n");
    d.insert(0, "x");
    assert!(!d.is_dirty(), "directory buffers are never dirty");

    let mut e = Buffer::errors("/etc");
    assert_eq!(e.path(), Some("/etc/+Errors"));
    assert!(e.is_errors_buf());
    e.insert(0, "err\n");
    assert!(!e.is_dirty(), "+Errors buffers are never dirty");
}

#[test]
fn untitled_buffer_has_empty_path_and_new_label() {
    let b = Buffer::untitled();
    assert_eq!(b.path(), None);
    assert_eq!(b.path_label(), "New");
    assert!(!b.is_dirty());
}

// ============================================================================
// 3. Undo/redo: transactional grouping of consecutive single-char typing
// ============================================================================

#[test]
fn undo_groups_consecutive_single_char_typing() {
    let mut f = TextField::new();
    for ch in "abc".chars() {
        let pos = f.dot().1;
        f.insert(pos, &ch.to_string());
    }
    assert_eq!(f.text(), "abc");
    // All three chars form ONE typing group: a single undo reverts all of them.
    assert!(f.can_undo());
    assert!(f.undo());
    assert_eq!(f.text(), "");
    assert!(!f.can_undo(), "typing group collapsed into one entry");
    // Redo restores all three chars and a valid caret at the end.
    assert!(f.redo());
    assert_eq!(f.text(), "abc");
    assert_eq!(f.dot(), (3, 3));
}

#[test]
fn undo_groups_backspace_with_typing() {
    let mut f = TextField::with_text("ab");
    f.collapse_dot(2);
    f.delete_range(1, 2); // backspace 'b'
    f.delete_range(0, 1); // backspace 'a'
    assert_eq!(f.text(), "");
    assert!(f.undo()); // one group
    assert_eq!(f.text(), "ab");
    assert!(!f.can_undo());
}

#[test]
fn multi_char_replace_is_its_own_transaction() {
    let mut f = TextField::new();
    f.insert(0, "a");
    f.insert(1, "b");
    f.replace_range(0, 2, "hello"); // multi-char paste/replace: atomic entry
    f.insert(5, "c"); // new typing group after the replace
    assert_eq!(f.text(), "helloc");
    assert!(f.undo()); // undoes only "c"
    assert_eq!(f.text(), "hello");
    assert!(f.undo()); // undoes the replace
    assert_eq!(f.text(), "ab");
    assert!(f.undo()); // undoes the "ab" typing group
    assert_eq!(f.text(), "");
    assert!(!f.can_undo());
    // Redo everything in order.
    assert!(f.redo());
    assert_eq!(f.text(), "ab");
    assert!(f.redo());
    assert_eq!(f.text(), "hello");
    assert!(f.redo());
    assert_eq!(f.text(), "helloc");
    assert!(!f.can_redo());
}

#[test]
fn undo_restores_selection_and_stays_valid() {
    let mut f = TextField::with_text("hello world");
    f.set_dot(0, 5); // select "hello"
    f.delete_range(0, 5);
    assert_eq!(f.text(), " world");
    assert_eq!(f.dot(), (0, 0));
    assert!(f.undo());
    assert_eq!(f.text(), "hello world");
    // Selection restored to what it was before the delete.
    assert_eq!(f.dot(), (0, 5));
}

#[test]
fn new_edit_clears_redo_stack() {
    let mut f = TextField::with_text("x");
    f.collapse_dot(1);
    f.delete_range(0, 1);
    assert_eq!(f.text(), "");
    assert!(f.undo());
    assert_eq!(f.text(), "x");
    assert!(f.can_redo());
    f.insert(1, "y");
    assert!(!f.can_redo(), "new edit clears redo");
    assert_eq!(f.text(), "xy");
}

// ============================================================================
// 4. Tag bar: left/right split, dirty square, user scratchpad preservation
// ============================================================================

#[test]
fn tag_file_buffer_default_layout() {
    let tag = TagBar::for_buffer("/foo/bar.txt", BufferKind::File, false);
    assert_eq!(
        tag.field.text(),
        format!("/foo/bar.txt{CLEAN_SQUARE} Del Snarf Get | Put Undo Redo Look")
    );
    assert_eq!(tag.left(), format!("/foo/bar.txt{CLEAN_SQUARE} Del Snarf Get"));
    assert_eq!(tag.right(), " Put Undo Redo Look");
}

#[test]
fn tag_dirty_file_fills_the_square() {
    let tag = TagBar::for_buffer("/foo/bar.txt", BufferKind::File, true);
    assert_eq!(
        tag.field.text(),
        format!("/foo/bar.txt{DIRTY_SQUARE} Del Snarf Get | Put Undo Redo Look")
    );
    assert!(tag.left().contains(DIRTY_SQUARE));
}

#[test]
fn tag_directory_and_errors_layouts() {
    let dir = TagBar::for_buffer("/etc/", BufferKind::Directory, false);
    assert_eq!(dir.field.text(), format!("/etc/{CLEAN_SQUARE} Del Snarf Get | "));
    assert_eq!(dir.right(), " ");

    let err = TagBar::for_buffer("/etc/+Errors", BufferKind::Errors, false);
    assert_eq!(err.field.text(), format!("/etc/+Errors{CLEAN_SQUARE} Del Snarf | "));
    assert_eq!(err.left(), format!("/etc/+Errors{CLEAN_SQUARE} Del Snarf"));
}

#[test]
fn tag_refresh_preserves_user_text_right_of_pipe() {
    let mut tag = TagBar::for_buffer("/foo/bar.txt", BufferKind::File, false);
    // User appends their own command to the scratchpad.
    let end = tag.field.len();
    tag.field.insert(end, " Edit");
    assert_eq!(tag.right(), " Put Undo Redo Look Edit");

    // Simulate a Get/Put refresh: file became dirty, path unchanged.
    tag.refresh("/foo/bar.txt", BufferKind::File, true);
    assert_eq!(tag.left(), format!("/foo/bar.txt{DIRTY_SQUARE} Del Snarf Get"));
    assert_eq!(tag.right(), " Put Undo Redo Look Edit", "user text preserved");
    assert_eq!(
        tag.field.text(),
        format!("/foo/bar.txt{DIRTY_SQUARE} Del Snarf Get | Put Undo Redo Look Edit")
    );

    // Refresh back to clean keeps the scratchpad too.
    tag.refresh("/foo/bar.txt", BufferKind::File, false);
    assert_eq!(tag.left(), format!("/foo/bar.txt{CLEAN_SQUARE} Del Snarf Get"));
    assert_eq!(tag.right(), " Put Undo Redo Look Edit");
}

#[test]
fn tag_split_at_first_pipe_only() {
    let mut tag = TagBar::for_buffer("/a.txt", BufferKind::File, false);
    let end = tag.field.len();
    tag.field.insert(end, " | second pipe");
    // Only the FIRST '|' splits left/right.
    assert_eq!(tag.right(), " Put Undo Redo Look | second pipe");
}

#[test]
fn build_tag_text_matches_spec_examples() {
    assert_eq!(
        build_tag_text("/p/f.txt", BufferKind::File, false),
        format!("/p/f.txt{CLEAN_SQUARE} Del Snarf Get | Put Undo Redo Look")
    );
    assert_eq!(
        build_tag_text("/p/f.txt", BufferKind::File, true),
        format!("/p/f.txt{DIRTY_SQUARE} Del Snarf Get | Put Undo Redo Look")
    );
    assert_eq!(
        build_tag_text("/dir/", BufferKind::Directory, false),
        format!("/dir/{CLEAN_SQUARE} Del Snarf Get | ")
    );
    assert_eq!(
        build_tag_text("/dir/+Errors", BufferKind::Errors, false),
        format!("/dir/+Errors{CLEAN_SQUARE} Del Snarf | ")
    );
}

// ============================================================================
// 5. working_dir() extraction (REQ-SH-01)
// ============================================================================

#[test]
fn working_dir_from_tag_path_token() {
    let tag = TagBar::for_buffer("/foo/bar.txt", BufferKind::File, false);
    assert_eq!(tag.working_dir().as_deref(), Some("/foo/"));

    // Dirty square attached to the path token does not disturb extraction.
    let dirty = TagBar::for_buffer("/foo/bar.txt", BufferKind::File, true);
    assert_eq!(dirty.working_dir().as_deref(), Some("/foo/"));

    // Directory buffer: the dir itself.
    let dir = TagBar::for_buffer("/etc/", BufferKind::Directory, false);
    assert_eq!(dir.working_dir().as_deref(), Some("/etc/"));

    // +Errors buffer: the parent directory of the error file.
    let err = TagBar::for_buffer("/etc/+Errors", BufferKind::Errors, false);
    assert_eq!(err.working_dir().as_deref(), Some("/etc/"));

    // Root-level file.
    let root = TagBar::for_buffer("/top.txt", BufferKind::File, false);
    assert_eq!(root.working_dir().as_deref(), Some("/"));

    // Untitled New buffer: no path -> None (caller falls back to shell cwd).
    let untitled = TagBar::for_buffer("New", BufferKind::Untitled, false);
    assert_eq!(untitled.working_dir(), None);
}

// ============================================================================
// 6. SnarfBuffer round-trips + Cut/Snarf/Paste across windows and zones
// ============================================================================

#[test]
fn snarf_buffer_round_trip() {
    let mut s = SnarfBuffer::new();
    assert!(s.is_empty());
    assert_eq!(s.get(), "");
    s.set("héllo → wörld");
    assert_eq!(s.get(), "héllo → wörld");
    assert_eq!(s.len(), "héllo → wörld".len());
    let taken = s.take();
    assert_eq!(taken, "héllo → wörld");
    assert!(s.is_empty());
    s.set("again");
    s.clear();
    assert!(s.is_empty());
    let s2 = SnarfBuffer::with_text("x");
    assert_eq!(s2.get(), "x");
    let s3 = SnarfBuffer::from("y");
    assert_eq!(s3.get(), "y");
}

#[test]
fn cut_snarf_paste_across_windows_and_zones() {
    let mut mgr = EditorManager::new();
    let v0 = mgr.open_file("/a.txt");
    let v1 = mgr.open_file("/b.txt");
    mgr.view_mut(v0).unwrap().body.load_bytes(b"hello world\n");
    mgr.view_mut(v1).unwrap().body.load_bytes(b"second\n");

    // Select "hello" in window 0 body and Snarf it.
    {
        let v = mgr.view_mut(v0).unwrap();
        v.set_zone(FocusZone::Body);
        v.body.set_dot(0, 5);
    }
    assert!(mgr.execute(v0, EditCommand::Snarf));
    assert_eq!(mgr.snarf().get(), "hello");

    // Paste into window 1 body at the end -> shared clipboard across windows.
    {
        let v = mgr.view_mut(v1).unwrap();
        let end = v.body.len();
        v.body.collapse_dot(end);
    }
    assert!(mgr.execute(v1, EditCommand::Paste));
    assert_eq!(mgr.view(v1).unwrap().body.text(), "second\nhello");

    // Cut "hello" out of window 1 (moves it back into the snarf buffer).
    {
        let v = mgr.view_mut(v1).unwrap();
        v.body.set_dot(7, 12);
    }
    assert!(mgr.execute(v1, EditCommand::Cut));
    assert_eq!(mgr.view(v1).unwrap().body.text(), "second\n");
    assert_eq!(mgr.snarf().get(), "hello");

    // Snarf from the TAG zone of window 0, paste into its BODY.
    {
        let v = mgr.view_mut(v0).unwrap();
        v.set_zone(FocusZone::Tag);
        let tag_len = v.tag.field.len();
        v.tag.field.set_dot(0, tag_len); // select whole tag line
    }
    assert!(mgr.execute(v0, EditCommand::Snarf));
    let tag_text = mgr.view(v0).unwrap().tag.field.text();
    assert_eq!(mgr.snarf().get(), tag_text);
    {
        let v = mgr.view_mut(v0).unwrap();
        v.set_zone(FocusZone::Body);
        let end = v.body.len();
        v.body.collapse_dot(end);
    }
    assert!(mgr.execute(v0, EditCommand::Paste));
    assert!(mgr.view(v0).unwrap().body.text().ends_with(&tag_text));

    // Cut on the tag zone removes the selection there but leaves the body alone.
    let body_before = mgr.view(v0).unwrap().body.text();
    {
        let v = mgr.view_mut(v0).unwrap();
        v.set_zone(FocusZone::Tag);
        v.tag.field.set_dot(0, 4);
    }
    assert!(mgr.execute(v0, EditCommand::Cut));
    assert_eq!(mgr.snarf().get(), &tag_text[..4]);
    assert!(!mgr.view(v0).unwrap().tag.field.text().starts_with("/a.t"));
    assert_eq!(mgr.view(v0).unwrap().body.text(), body_before);

    assert!(!mgr.execute(99, EditCommand::Undo));
}

#[test]
fn undo_redo_commands_run_on_focused_zone_only() {
    let mut mgr = EditorManager::new();
    let v = mgr.open_untitled();
    {
        let view = mgr.view_mut(v).unwrap();
        view.body.insert(0, "body-text");
        view.tag.field.insert(view.tag.field.len(), " extra");
    }
    let tag_before = mgr.view(v).unwrap().tag.field.text();

    // Focus Body: Undo reverts the body edit only.
    {
        let view = mgr.view_mut(v).unwrap();
        view.set_zone(FocusZone::Body);
    }
    assert!(mgr.execute(v, EditCommand::Undo));
    assert_eq!(mgr.view(v).unwrap().body.text(), "");
    assert_eq!(mgr.view(v).unwrap().tag.field.text(), tag_before);
    assert!(mgr.execute(v, EditCommand::Redo));
    assert_eq!(mgr.view(v).unwrap().body.text(), "body-text");

    // Focus Tag: Undo reverts the tag user edit (" extra") only, keeping the dirty square!
    {
        let view = mgr.view_mut(v).unwrap();
        view.set_zone(FocusZone::Tag);
    }
    let tag_full = mgr.view(v).unwrap().tag.field.text();
    assert!(mgr.execute(v, EditCommand::Undo));
    let tag_after_undo = mgr.view(v).unwrap().tag.field.text();
    assert_ne!(tag_after_undo, tag_full);
    assert!(
        !tag_after_undo.ends_with(" extra"),
        "tag Undo must revert user edit ' extra', got: {tag_after_undo}"
    );
    assert!(
        mgr.view(v).unwrap().tag.left().contains(DIRTY_SQUARE),
        "tag Undo must not desync the dirty square while body is dirty"
    );
    assert_eq!(mgr.view(v).unwrap().body.text(), "body-text", "body untouched");
}

#[test]
fn body_edit_refreshes_tag_dirty_square() {
    let mut mgr = EditorManager::new();
    let v = mgr.open_file("/a.txt");
    mgr.view_mut(v).unwrap().body.load_bytes(b"data\n");
    assert!(!mgr.view(v).unwrap().body.is_dirty());
    assert!(mgr.view(v).unwrap().tag.left().contains(CLEAN_SQUARE));

    mgr.view_mut(v).unwrap().body.insert(0, "x");
    // sync_tag happens through execute(); also call directly to simulate render pass
    mgr.view_mut(v).unwrap().sync_tag();
    assert!(mgr.view(v).unwrap().body.is_dirty());
    assert!(mgr.view(v).unwrap().tag.left().contains(DIRTY_SQUARE));
}

// ============================================================================
// 7. Disk stamp: FNV-1a + size, external-change detection on Get/Put
// ============================================================================

#[test]
fn fnv1a64_known_vectors() {
    assert_eq!(fnv1a64(b""), 0xcbf2_9ce4_8422_2325);
    assert_eq!(fnv1a64(b"a"), 0xaf63_dc4c_8601_ec8c);
    assert_eq!(fnv1a64(b"foobar"), 0x8594_4171_f739_67e8);
}

#[test]
fn disk_stamp_detects_external_changes() {
    let mut b = Buffer::file("/a.txt");
    b.load_bytes(b"version-1\n");
    let stamp = b.disk_stamp().unwrap();
    assert_eq!(stamp, disk_stamp(b"version-1\n"));

    // Same content -> not modified.
    assert!(!b.externally_modified(b"version-1\n"));
    // Content changed externally -> detected.
    assert!(b.externally_modified(b"version-2\n"));
    // Same bytes, different size only -> still detected (size mixed in).
    assert!(b.externally_modified(b"version-1\n\n"));
    assert_ne!(disk_stamp(b"abc"), disk_stamp(b"abc\0"));

    // After saving, the stamp re-baselines on the current content.
    b.insert(0, "local edit ");
    b.mark_saved();
    let saved = b.to_bytes();
    assert!(!b.externally_modified(&saved));
    assert!(b.externally_modified(b"something else"));
}

// ============================================================================
// 8. Gap buffer stress: mixed edits keep text consistent
// ============================================================================

#[test]
fn gap_buffer_mixed_edits_stay_consistent() {
    let mut f = TextField::new();
    let mut expected = String::new();
    // Interleave inserts at front/middle/back and deletes; compare against a String model.
    // (120 iterations stay below the 256-entry undo cap so the final undo-all is exact.)
    for i in 0..120u32 {
        let pos = (i as usize * 7) % (expected.len() + 1);
        let ch = char::from(b'a' + (i % 26) as u8);
        let mut s = String::new();
        s.push(ch);
        f.insert(pos, &s);
        expected.insert_str(expected.floor_char_boundary(pos.min(expected.len())), &s);
        if i % 3 == 0 && !expected.is_empty() {
            let dpos = expected.floor_char_boundary((i as usize) % expected.len());
            let dend = expected.floor_char_boundary((dpos + 2).min(expected.len()));
            f.delete_range(dpos, dend);
            expected.replace_range(dpos..dend, "");
        }
        assert_eq!(f.text(), expected, "diverged at step {i}");
        assert!(core::str::from_utf8(f.text().as_bytes()).is_ok());
    }
    // Undo everything.
    while f.undo() {}
    assert_eq!(f.text(), "");
    assert!(!f.can_undo());
}

// Helper used above: String floor char boundary (core does not expose it on str in
// no_std prelude paths we rely on here, so implement locally).
trait FloorCharBoundary {
    fn floor_char_boundary(&self, pos: usize) -> usize;
}

impl FloorCharBoundary for String {
    fn floor_char_boundary(&self, pos: usize) -> usize {
        let mut p = pos.min(self.len());
        while !self.is_char_boundary(p) {
            p -= 1;
        }
        p
    }
}

#[test]
fn editor_manager_open_kinds() {
    let mut mgr = EditorManager::new();
    assert!(mgr.is_empty());
    let a = mgr.open_untitled();
    let b = mgr.open_file("/x");
    let c = mgr.open_directory("/etc");
    let d = mgr.open_errors("/etc");
    assert_eq!(mgr.len(), 4);
    assert_eq!(mgr.view(a).unwrap().body.path_label(), "New");
    assert_eq!(mgr.view(b).unwrap().body.path(), Some("/x"));
    assert_eq!(mgr.view(c).unwrap().body.path(), Some("/etc/"));
    assert_eq!(mgr.view(d).unwrap().body.path(), Some("/etc/+Errors"));
    assert_eq!(mgr.view(d).unwrap().tag.left(), format!("/etc/+Errors{CLEAN_SQUARE} Del Snarf"));
    let closed = mgr.close(a);
    assert!(closed.is_some());
    assert_eq!(mgr.len(), 3);
    assert!(mgr.close(42).is_none());
}

#[test]
fn gap_text_vec_round_trip_and_stamp() {
    let texts: Vec<String> = vec![
        String::new(),
        String::from("ascii"),
        String::from("héllo → wörld, こんにちは"),
        "x".repeat(5000),
    ];
    for t in &texts {
        let mut g = super::GapText::from_bytes_lossy(t.as_bytes());
        assert_eq!(g.text(), *t);
        assert_eq!(g.to_bytes(), t.as_bytes().to_vec());
        assert_eq!(disk_stamp(&g.to_bytes()), disk_stamp(t.as_bytes()));
        // delete then re-insert keeps stamp stable
        let n = g.len();
        let removed = g.delete_range(0, n.min(3));
        g.insert_str(0, &removed);
        assert_eq!(g.text(), *t);
    }
}

// ============================================================================
// 9. Regressions: monotonic rev, save-sealing, gap footprint, tag dot/undo,
//    empty Cut/Snarf, stable view IDs, font glyphs, and KlastEditActor wiring
// ============================================================================

#[test]
fn save_undo_then_branching_edit_never_collides_with_saved_rev() {
    let mut b = Buffer::file("/a.txt");
    b.load_bytes(b"hello");
    assert!(!b.is_dirty());

    // Edit 1 -> Save
    b.replace_range(5, 5, "!");
    assert_eq!(b.text(), "hello!");
    assert!(b.is_dirty());
    b.mark_saved();
    assert!(!b.is_dirty());

    // Undo back to "hello" -> now dirty relative to saved "hello!"
    assert!(b.undo());
    assert_eq!(b.text(), "hello");
    assert!(b.is_dirty());

    // Branching Edit 2 ("hello?") MUST stay dirty (must never collide with saved_rev!)
    b.replace_range(5, 5, "?");
    assert_eq!(b.text(), "hello?");
    assert!(
        b.is_dirty(),
        "branching edit after save+undo collided with saved_rev"
    );

    // Undoing Edit 2 back to "hello" is still dirty relative to saved "hello!"
    assert!(b.undo());
    assert_eq!(b.text(), "hello");
    assert!(b.is_dirty());
}

#[test]
fn save_seals_typing_group_so_post_save_typing_undoes_to_saved_state() {
    let mut b = Buffer::file("/s.txt");
    b.insert(0, "a");
    b.insert(1, "b");
    b.mark_saved();
    assert!(!b.is_dirty());

    // Consecutive typing right after save must start a fresh undo group.
    b.insert(2, "c");
    b.insert(3, "d");
    assert_eq!(b.text(), "abcd");
    assert!(b.is_dirty());

    assert!(b.undo());
    assert_eq!(b.text(), "ab");
    assert!(
        !b.is_dirty(),
        "one undo after post-save typing must land cleanly on saved_rev"
    );
}

#[test]
fn gap_text_consumes_gap_without_bloating_on_cursor_jump() {
    let mut g = super::GapText::from_text(&"x".repeat(10_000));
    let initial_backing = g.backing_len();
    assert!(initial_backing <= 10_000 + 128);

    // Jump from end to byte 0 and type 10 single characters: must use the free gap
    // without allocating ~10 KiB of extra gap bytes.
    g.insert_str(0, "0");
    let gap_after_first = g.gap_len();
    for ch in "123456789".chars() {
        let mut buf = [0u8; 4];
        g.insert_str(0, ch.encode_utf8(&mut buf));
    }
    assert_eq!(g.gap_len() + 9, gap_after_first, "inserts must consume gap");
    assert!(
        g.backing_len() <= 10_010 + 128,
        "cursor jump bloated backing vec to {}",
        g.backing_len()
    );

    // Deleting a large 8 KiB span compacts retained idle gap capacity.
    let _ = g.delete_range(100, 8_100);
    assert!(
        g.backing_len() <= 2_010 + 128,
        "large delete retained excessive gap: {}",
        g.backing_len()
    );
}

#[test]
fn tag_refresh_preserves_dot_and_tag_undo_redo_even_across_path_renames() {
    let mut mgr = EditorManager::new();
    let v = mgr.open_untitled();

    // User appends " |sort" and " |trim" (two separate transactions via replace_range)
    // and undoes " |trim" so Tag has a non-empty Redo stack, then selects "Put" in Tag.
    {
        let view = mgr.view_mut(v).unwrap();
        let end1 = view.tag.field.len();
        view.tag.field.replace_range(end1, end1, " |sort");
        let end2 = view.tag.field.len();
        view.tag.field.replace_range(end2, end2, " |trim");
        assert!(view.tag.field.undo());
        assert!(view.tag.field.can_redo());

        let tag_txt = view.tag.field.text();
        let put_start = tag_txt.find("Put").unwrap();
        view.tag.field.set_dot(put_start, put_start + 3);
    }

    // Perform body Snarf, Paste, Undo, Redo (flipping dirty square) and verify Tag's
    // selection ("Put") and Tag's redo stack survive completely intact!
    mgr.snarf_mut().set("hello");
    assert!(mgr.execute(v, EditCommand::Paste));
    assert!(mgr.execute(v, EditCommand::Snarf));
    assert!(mgr.execute(v, EditCommand::Undo));
    assert!(mgr.execute(v, EditCommand::Redo));

    {
        let view = mgr.view(v).unwrap();
        let (ds, de) = view.tag.field.dot();
        assert_eq!(view.tag.field.text_range(ds, de), "Put");
        assert!(view.tag.field.can_redo(), "body edits must not clear tag redo");
    }

    // Rename buffer from "New" (3B) to "/projects/demo.ks" (17B) and sync tag:
    // "Put" selection and tag Redo/Undo right of '|' must shift and still work!
    {
        let view = mgr.view_mut(v).unwrap();
        view.body.set_path(Some(String::from("/projects/demo.ks")));
        view.sync_tag();
        let (ds, de) = view.tag.field.dot();
        assert_eq!(view.tag.field.text_range(ds, de), "Put");
        assert!(view.tag.field.redo());
        assert!(view.tag.field.text().ends_with(" |sort |trim"));
        assert!(view.tag.field.undo());
        assert!(view.tag.field.text().ends_with(" |sort"));
        assert!(view.tag.field.undo());
        assert!(!view.tag.field.text().ends_with(" |sort"));
    }
}

#[test]
fn empty_cut_snarf_and_noop_edits_preserve_snarf_and_clean_state() {
    let mut mgr = EditorManager::new();
    let v = mgr.open_file("/clean.txt");
    mgr.view_mut(v).unwrap().body.load_bytes(b"hello");
    mgr.snarf_mut().set("keep-me");

    // Collapsed caret (2, 2): Snarf and Cut must leave snarf and clean state untouched.
    mgr.view_mut(v).unwrap().body.collapse_dot(2);
    assert!(mgr.execute(v, EditCommand::Snarf));
    assert_eq!(mgr.snarf().get(), "keep-me");
    assert!(!mgr.view(v).unwrap().body.is_dirty());

    assert!(mgr.execute(v, EditCommand::Cut));
    assert_eq!(mgr.snarf().get(), "keep-me");
    assert!(!mgr.view(v).unwrap().body.is_dirty());

    // Direct no-op TextField calls must not bump rev, dirty flag, or clear redo.
    let b = &mut mgr.view_mut(v).unwrap().body;
    let rev0 = b.rev();
    b.insert(2, "");
    assert_eq!(b.rev(), rev0);
    assert_eq!(b.delete_range(2, 2), "");
    assert_eq!(b.rev(), rev0);
    b.replace_range(2, 2, "");
    assert_eq!(b.rev(), rev0);
    assert!(!b.is_dirty());
}

#[test]
fn single_char_replace_newlines_and_non_adjacent_post_delete_do_not_mismerge() {
    // 1. Single-char replace_range is atomic and does not merge into prior typing.
    let mut f = TextField::new();
    f.insert(0, "a");
    f.insert(1, "b");
    f.replace_range(1, 2, "Z");
    assert_eq!(f.text(), "aZ");
    assert!(f.undo());
    assert_eq!(f.text(), "ab");
    assert!(f.undo());
    assert_eq!(f.text(), "");

    // 2. Delete 'c' in "abcd" -> "abd", then insert '!' after 'd' (pos 3 != caret 2): separate steps.
    let mut g = TextField::with_text("abcd");
    g.delete_range(2, 3);
    g.insert(3, "!");
    assert_eq!(g.text(), "abd!");
    assert!(g.undo());
    assert_eq!(g.text(), "abd");
    assert!(g.undo());
    assert_eq!(g.text(), "abcd");

    // 3. Newline splits typing groups across lines.
    let mut h = TextField::new();
    for ch in "hi\nyo".chars() {
        let p = h.dot().1;
        h.insert(p, &ch.to_string());
    }
    assert_eq!(h.text(), "hi\nyo");
    assert!(h.undo());
    assert_eq!(h.text(), "hi\n");
    assert!(h.undo());
    assert_eq!(h.text(), "hi");
    assert!(h.undo());
    assert_eq!(h.text(), "");
}

#[test]
fn editor_manager_close_keeps_remaining_view_ids_stable() {
    let mut mgr = EditorManager::new();
    let v0 = mgr.open_file("/a.txt");
    let v1 = mgr.open_file("/b.txt");
    let v2 = mgr.open_file("/c.txt");

    assert!(mgr.close(v0).is_some());
    assert!(mgr.view(v0).is_none());
    assert_eq!(mgr.view(v1).unwrap().body.path(), Some("/b.txt"));
    assert_eq!(mgr.view(v2).unwrap().body.path(), Some("/c.txt"));

    let v3 = mgr.open_file("/d.txt");
    assert_ne!(v3, v0);
    assert_ne!(v3, v1);
    assert_ne!(v3, v2);
    assert_eq!(mgr.view(v3).unwrap().body.path(), Some("/d.txt"));
}

#[test]
fn working_dir_and_gfx_font_cover_clean_and_dirty_squares() {
    let mut tag = TagBar::for_buffer("/foo/bar.txt", BufferKind::File, false);
    // Insert text without whitespace directly after the square indicator: must not leak '□'.
    let sq_end = "/foo/bar.txt".len() + CLEAN_SQUARE.len_utf8();
    tag.field.insert(sq_end, "/bogus/tail");
    assert_eq!(tag.working_dir().as_deref(), Some("/foo/"));

    let q_glyph = klastos_gfx::glyph_8x16('?');
    let clean_glyph = klastos_gfx::glyph_8x16(CLEAN_SQUARE);
    let dirty_glyph = klastos_gfx::glyph_8x16(DIRTY_SQUARE);
    assert_ne!(clean_glyph, q_glyph, "CLEAN_SQUARE must not render as '?'");
    assert_ne!(dirty_glyph, q_glyph, "DIRTY_SQUARE must not render as '?'");
    assert_ne!(clean_glyph, dirty_glyph, "clean and dirty squares must be distinct");
}

#[test]
fn klastedit_actor_wires_buffer_undo_redo_and_snarf_end_to_end() {
    use alloc::boxed::Box;
    use klastos_hal::ClockSource;
    use klastos_hal::UartDevice;
    use klastos_hal::error::{HalError, WouldBlock};
    use klastos_kernel::{Actor, Context, Message, Scheduler, StorageCmd, StorageEvent};
    use crate::editor::{EDITOR_ACTOR_NAME, KlastEditActor};
    use crate::storage::STORAGE_ACTOR_NAME;

    struct DummyClock(u64);
    impl ClockSource for DummyClock {
        fn frequency_hz(&self) -> u64 {
            1_000_000
        }
        fn now_ticks(&self) -> u64 {
            self.0
        }
    }

    struct NullUart;
    impl UartDevice for NullUart {
        fn init(&mut self) -> Result<(), HalError> {
            Ok(())
        }
        fn try_read_byte(&mut self) -> Option<u8> {
            None
        }
        fn try_write_byte(&mut self, _byte: u8) -> Result<(), WouldBlock> {
            Ok(())
        }
        fn flush(&mut self) {}
    }

    struct MemStorage {
        data: Vec<u8>,
    }
    impl Actor for MemStorage {
        fn name(&self) -> &'static str {
            STORAGE_ACTOR_NAME
        }
        fn handle(&mut self, msg: Message, ctx: &mut Context<'_>) {
            if let Message::StorageRequest { reply_to, cmd } = msg {
                match cmd {
                    StorageCmd::ReadFile { path } => {
                        let _ = ctx.send(
                            reply_to,
                            Message::StorageResponse(StorageEvent::FileData {
                                path,
                                data: self.data.clone(),
                            }),
                        );
                    }
                    StorageCmd::WriteFile { data, .. } => {
                        self.data = data;
                        let _ = ctx.send(
                            reply_to,
                            Message::StorageResponse(StorageEvent::Ok {
                                message: String::from("ok"),
                            }),
                        );
                    }
                    _ => {}
                }
            }
        }
    }

    let mut sched = Scheduler::new();
    let mut uart = NullUart;
    let mut clock = DummyClock(1_000);
    let _storage_id = sched.spawn(Box::new(MemStorage {
        data: b"beta\nalpha\n".to_vec(),
    }));
    let ed_id = sched.spawn(Box::new(KlastEditActor::new(String::from("/demo.ks"))));
    sched.subscribe_ticks(ed_id);
    sched.run_until_quiescent(&clock, 32);

    // Enter Insert mode (`i`), type "123", press Esc (>40ms tick),
    // then `yy`, `p` (paste line), `:exec sort\r`!
    for &b in b"i123" {
        let _ = sched.post(ed_id, Message::SerialRx(b));
    }
    let _ = sched.post(ed_id, Message::SerialRx(0x1B));
    sched.run_until_quiescent(&clock, 32);
    clock.0 += 60_000;
    let _ = sched.poll_io_and_step(&mut uart, &clock, ed_id, None);

    for &b in b"yyp:exec sort\r" {
        let _ = sched.post(ed_id, Message::SerialRx(b));
    }
    sched.run_until_quiescent(&clock, 64);

    // Undo 1 step (undoes `:exec sort`), Redo (`U`), then Undo all 3 steps
    // (sort -> paste -> "123") back to saved_rev so `:q\r` exits cleanly without warning!
    let _ = sched.post(ed_id, Message::SerialRx(b'u'));
    let _ = sched.post(ed_id, Message::SerialRx(b'U'));
    for _ in 0..3 {
        let _ = sched.post(ed_id, Message::SerialRx(b'u'));
    }
    for &b in b":q\r" {
        let _ = sched.post(ed_id, Message::SerialRx(b));
    }
    sched.run_until_quiescent(&clock, 64);
    assert!(
        sched.lookup_by_name(EDITOR_ACTOR_NAME).is_none(),
        "undoing all edits back to saved_rev must clear dirty state so :q exits cleanly"
    );

    let direct = KlastEditActor::new(String::from("/unit.ks"));
    assert_eq!(direct.buffer().path(), Some("/unit.ks"));
    assert!(!direct.buffer().is_dirty());
    assert!(direct.snarf().is_empty());
}
