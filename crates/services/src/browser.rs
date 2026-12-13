// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! `KlastBrowserActor`: native KlastOS window actor powered by the shared `#![no_std]` + `alloc`
//! [`klast_core`] browser engine.
//!
//! Delegates URL sanitization & smart frontend rewriting ([`klast_core::rewrite_url`]), relative
//! URL resolution ([`klast_core::resolve_url`]), HTML/Markdown/Gemtext parsing & tracker/cookie
//! bloat filtering ([`klast_core::parse_document`]), Markdown export ([`klast_core::dom_to_markdown`]),
//! and pixel-accurate viewport layout ([`klast_core::layout_document`]) directly to `klast-core`,
//! translating [`klast_core::RenderOp`] primitives into `CompositorActor` [`DrawList`] commands.

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

pub use klast_core::{DomNode, ParsedDocument};
use klast_core::{
    BoxKind, DocumentFormat, InlineSpan, LayoutResult, MIDNIGHT_READER, ParseOptions, RenderOp,
    TextRole, Viewport, dom_to_markdown, layout_document, normalize_path, parse_document,
    parse_html, parse_markdown, resolve_local_or_web_href, rewrite_http_request_url,
    slugify_page_title,
};
use klastos_gfx::{FONT_HEIGHT, FONT_WIDTH, Rect};
use klastos_kernel::{
    Actor, Context, DrawList, Message, StorageCmd, StorageEvent, WindowId, WmAction,
};

use crate::compositor::COMPOSITOR_ACTOR_NAME;
use crate::http::{ActorHttpClient, HttpClient as _};
use crate::storage::STORAGE_ACTOR_NAME;

/// Canonical actor name reported by [`KlastBrowserActor`] in `ps` and `top`.
pub const BROWSER_ACTOR_NAME: &str = "klast";

/// Default local landing file opened when `klast` is launched without arguments.
pub const DEFAULT_START_TARGET: &str = "/bookmarks.md";

const ADDR_BAR_H: u32 = 26;
const STATUS_BAR_H: u32 = 22;
const ESC_DISAMBIG_US: u64 = 40_000;

// KlastBrowser Midnight Reader Palette (`0x00RRGGBB`, shared from `klast_core::MIDNIGHT_READER`)
const BR_BG: u32 = MIDNIGHT_READER.bg;
const BR_ADDR_BG: u32 = MIDNIGHT_READER.addr_bg;
const BR_ADDR_BORDER: u32 = MIDNIGHT_READER.addr_border;
const BR_STATUS_BG: u32 = MIDNIGHT_READER.status_bg;
const BR_STATUS_BORDER: u32 = MIDNIGHT_READER.status_border;

const BR_BADGE_TLS_BG: u32 = MIDNIGHT_READER.badge_tls_bg;
const BR_BADGE_HTTP_BG: u32 = MIDNIGHT_READER.badge_http_bg;
const BR_BADGE_LOCAL_BG: u32 = MIDNIGHT_READER.badge_local_bg;
const BR_PROMPT_BG: u32 = MIDNIGHT_READER.prompt_bg;

const BR_H1_FG: u32 = MIDNIGHT_READER.h1_fg;
const BR_H1_BG: u32 = MIDNIGHT_READER.h1_bg;
const BR_H2_FG: u32 = MIDNIGHT_READER.h2_fg;
const BR_H3_FG: u32 = MIDNIGHT_READER.h3_fg;
const BR_TEXT_FG: u32 = MIDNIGHT_READER.text_fg;
const BR_TEXT_BRIGHT: u32 = MIDNIGHT_READER.text_bright;
const BR_MUTED_FG: u32 = MIDNIGHT_READER.muted_fg;
const BR_LINK_FG: u32 = MIDNIGHT_READER.link_fg;
const BR_LINK_IDX_FG: u32 = MIDNIGHT_READER.link_idx_fg;
const BR_LINK_IDX_BG: u32 = MIDNIGHT_READER.link_idx_bg;
const BR_QUOTE_BAR: u32 = MIDNIGHT_READER.quote_bar;
const BR_QUOTE_BG: u32 = MIDNIGHT_READER.quote_bg;
const BR_QUOTE_FG: u32 = MIDNIGHT_READER.quote_fg;
const BR_CODE_BG: u32 = MIDNIGHT_READER.code_bg;
const BR_CODE_BORDER: u32 = MIDNIGHT_READER.code_border;
const BR_CODE_FG: u32 = MIDNIGHT_READER.code_fg;
const BR_INLINE_CODE_BG: u32 = MIDNIGHT_READER.inline_code_bg;
const BR_WARN_FG: u32 = MIDNIGHT_READER.warn_fg;

fn local_path_to_file_url(path: &str) -> String {
    let norm = normalize_path(path);
    format!("file://{norm}")
}

fn target_to_local_path(target: &str) -> Option<String> {
    if let Some(rest) = target.strip_prefix("file://") {
        Some(normalize_path(rest))
    } else if !target.contains("://") && !target.starts_with("about:") {
        Some(normalize_path(target))
    } else {
        None
    }
}

/// Applies `klast-core`'s privacy sanitizer and lightweight endpoint rewriter
/// (`en.wikipedia.org` -> `en.m.wikipedia.org`, `reddit.com` -> `old.reddit.com`,
/// stripping `utm_*`, `fbclid`, `gclid`, `si`, and URL `#fragment` suffixes for HTTP/1.1 requests).
pub fn rewrite_url(raw: &str) -> String {
    rewrite_http_request_url(raw)
}

/// Resolves a link `href` relative to `base` (either an `http(s)://` URL or a local FAT32 path)
/// via [`klast_core::resolve_local_or_web_href`].
pub fn resolve_href(base: &str, href: &str) -> Option<String> {
    resolve_local_or_web_href(base, href)
}

/// Parses an HTML document into a [`klast_core::ParsedDocument`] AST with bloat/tracker filtering.
pub fn parse_html_to_dom(html: &str, fallback_title: &str) -> ParsedDocument {
    let mut doc = parse_html(html, fallback_title, &ParseOptions::default());
    if doc.title.trim().is_empty() {
        doc.title = String::from(fallback_title);
    }
    doc
}

/// Parses a Markdown document into a [`klast_core::ParsedDocument`] AST with numbered hyperlinks.
pub fn parse_markdown_to_dom(md: &str, fallback_title: &str) -> ParsedDocument {
    let mut doc = parse_markdown(md, fallback_title, &ParseOptions::default());
    if doc.title.trim().is_empty() {
        doc.title = String::from(fallback_title);
    }
    doc
}

/// Serializes a [`klast_core::ParsedDocument`] into clean Markdown via [`klast_core::dom_to_markdown`].
pub fn render_dom_to_markdown(doc: &ParsedDocument, source_url: &str) -> String {
    dom_to_markdown(&doc.title, source_url, &doc.nodes)
}

fn make_status_document(title: &str, heading: &str, detail: &str, quote: Option<&str>) -> ParsedDocument {
    let mut nodes = vec![
        DomNode::heading_text(1, heading),
        DomNode::Paragraph(vec![InlineSpan::Text(String::from(detail))]),
    ];
    if let Some(q) = quote {
        nodes.push(DomNode::quote_text(q));
    }
    ParsedDocument {
        title: String::from(title),
        format: DocumentFormat::Markdown,
        nodes,
        links: Vec::new(),
        blocked_count: 0,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PromptMode {
    None,
    GotoLink,
    OpenTarget,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CsiState {
    None,
    InBracket,
}

#[derive(Debug, Clone)]
enum PendingStorageOp {
    None,
    LoadPage { target: String },
    EnsureBookmarksDir { slug_path: String, payload: Vec<u8> },
    WriteBookmark { slug_path: String },
}

/// Native `klast` web & Markdown browser actor powered by [`klast_core`] and `CompositorActor`.
pub struct KlastBrowserActor {
    current_target: String,
    used_tls13: bool,
    is_local_file: bool,
    history: Vec<String>,
    doc: ParsedDocument,
    cached_layout: Option<LayoutResult>,
    selected_link: Option<usize>,
    scroll_row: usize,
    prompt_mode: PromptMode,
    prompt_buf: String,
    status_msg: String,
    http_client: ActorHttpClient,
    active_http_req: Option<(u64, String)>,
    pending_storage: PendingStorageOp,
    last_was_cr: bool,
    pending_esc_us: Option<u64>,
    csi_state: CsiState,
    csi_digits: u32,
    window_id: Option<WindowId>,
    win_w: u32,
    win_h: u32,
    win_focused: bool,
    gui_dirty: bool,
}

impl KlastBrowserActor {
    /// Constructs a new [`KlastBrowserActor`] navigating initially to `initial_target`
    /// (`http://...`, `https://...`, or a canonical local FAT32 `.md`/`.html` path).
    pub fn new(initial_target: String) -> Self {
        let rewritten = if initial_target.starts_with("http://")
            || initial_target.starts_with("https://")
        {
            rewrite_url(&initial_target)
        } else if let Some(local) = target_to_local_path(&initial_target) {
            local
        } else {
            initial_target
        };
        let is_local = target_to_local_path(&rewritten).is_some();
        let placeholder = ParsedDocument {
            title: String::from("Loading..."),
            format: DocumentFormat::Markdown,
            nodes: vec![DomNode::Paragraph(vec![InlineSpan::Text(format!(
                "Fetching {rewritten} ..."
            ))])],
            links: Vec::new(),
            blocked_count: 0,
        };

        Self {
            current_target: rewritten.clone(),
            used_tls13: rewritten.starts_with("https://"),
            is_local_file: is_local,
            history: Vec::new(),
            doc: placeholder,
            cached_layout: None,
            selected_link: None,
            scroll_row: 0,
            prompt_mode: PromptMode::None,
            prompt_buf: String::with_capacity(64),
            status_msg: format!("Loading {rewritten} ..."),
            http_client: ActorHttpClient::new(),
            active_http_req: None,
            pending_storage: PendingStorageOp::None,
            last_was_cr: false,
            pending_esc_us: None,
            csi_state: CsiState::None,
            csi_digits: 0,
            window_id: None,
            win_w: 0,
            win_h: 0,
            win_focused: true,
            gui_dirty: true,
        }
    }

    fn window_title(&self) -> String {
        format!("klast — {}", self.doc.title)
    }

    fn sync_window_title(&self, ctx: &mut Context<'_>) {
        if let (Some(win_id), Some(comp_id)) =
            (self.window_id, ctx.lookup_actor(COMPOSITOR_ACTOR_NAME))
        {
            let _ = ctx.send(
                comp_id,
                Message::SetWindowTitle {
                    window_id: win_id,
                    title: self.window_title(),
                },
            );
        }
    }

    fn body_viewport(&self) -> Viewport {
        let body_w = self.win_w.saturating_sub(20).max(20 * FONT_WIDTH);
        let body_h = self
            .win_h
            .saturating_sub(ADDR_BAR_H + STATUS_BAR_H + 8)
            .max(FONT_HEIGHT);
        Viewport::pixels(body_w, body_h, FONT_WIDTH, FONT_HEIGHT)
    }

    fn visible_rows(&self) -> usize {
        self.body_viewport().rows()
    }

    fn rebuild_layout(&mut self) {
        let vp = self.body_viewport();
        let layout = layout_document(&self.doc, vp, self.scroll_row, self.selected_link);
        self.scroll_row = layout.clamped_scroll;
        self.cached_layout = Some(layout);
        self.gui_dirty = true;
    }

    fn scroll_link_into_view(&mut self, link_idx: usize) {
        if self.cached_layout.is_none() {
            self.rebuild_layout();
        }
        if let Some(line) = self
            .cached_layout
            .as_ref()
            .and_then(|l| l.line_for_link(link_idx))
        {
            let vis = self.visible_rows();
            if line < self.scroll_row {
                self.scroll_row = line;
            } else if line >= self.scroll_row + vis {
                self.scroll_row = line.saturating_sub(vis / 2);
            }
        }
        self.rebuild_layout();
    }

    fn navigate_to(&mut self, raw_target: String, push_history: bool, ctx: &mut Context<'_>) {
        let target = if raw_target.starts_with("http://") || raw_target.starts_with("https://") {
            rewrite_url(&raw_target)
        } else if let Some(local_from_file) = raw_target.strip_prefix("file://") {
            normalize_path(local_from_file)
        } else if raw_target.starts_with('/') {
            normalize_path(&raw_target)
        } else {
            resolve_href(&self.current_target, &raw_target)
                .unwrap_or_else(|| normalize_path(&format!("/{raw_target}")))
        };

        if push_history && !self.current_target.is_empty() && self.current_target != target {
            self.history.push(self.current_target.clone());
        }

        self.current_target = target.clone();
        self.scroll_row = 0;
        self.selected_link = None;

        if target.starts_with("http://") || target.starts_with("https://") {
            self.is_local_file = false;
            self.used_tls13 = target.starts_with("https://");
            match self.http_client.get_async(target.clone(), ctx) {
                Ok(req_id) => {
                    self.active_http_req = Some((req_id, target.clone()));
                    self.status_msg = format!("Fetching {target} via NetActor...");
                }
                Err(e) => {
                    self.status_msg = format!("error: {e}");
                }
            }
        } else {
            self.is_local_file = true;
            self.used_tls13 = false;
            if let Some(storage_id) = ctx.lookup_actor(STORAGE_ACTOR_NAME) {
                self.pending_storage = PendingStorageOp::LoadPage {
                    target: target.clone(),
                };
                let _ = ctx.send(
                    storage_id,
                    Message::StorageRequest {
                        reply_to: ctx.self_id(),
                        cmd: StorageCmd::ReadFile { path: target },
                    },
                );
                self.status_msg = format!("Reading '{}' from StorageActor...", self.current_target);
            } else {
                self.status_msg = String::from("error: StorageActor unavailable");
            }
        }
        self.gui_dirty = true;
    }

    fn save_current_as_markdown(&mut self, ctx: &mut Context<'_>) {
        let Some(storage_id) = ctx.lookup_actor(STORAGE_ACTOR_NAME) else {
            self.status_msg = String::from("error: StorageActor unavailable");
            self.gui_dirty = true;
            return;
        };

        let slug = slugify_page_title(&self.doc.title, 24);
        let filename = format!("{slug}.md");
        let slug_path = format!("/bookmarks/{filename}");
        let md_payload = render_dom_to_markdown(&self.doc, &self.current_target).into_bytes();

        self.pending_storage = PendingStorageOp::EnsureBookmarksDir {
            slug_path: slug_path.clone(),
            payload: md_payload,
        };
        self.status_msg = format!("Saving clean Markdown -> '{slug_path}'...");
        self.gui_dirty = true;

        let _ = ctx.send(
            storage_id,
            Message::StorageRequest {
                reply_to: ctx.self_id(),
                cmd: StorageCmd::MakeDir {
                    path: String::from("/bookmarks"),
                },
            },
        );
    }

    fn close_browser(&mut self, ctx: &mut Context<'_>) {
        if let (Some(win_id), Some(comp_id)) =
            (self.window_id.take(), ctx.lookup_actor(COMPOSITOR_ACTOR_NAME))
        {
            let _ = ctx.send(
                comp_id,
                Message::WmCommand {
                    reply_to: None,
                    action: WmAction::CloseWindow(win_id),
                },
            );
        }
        ctx.emit_console(format!(
            "[KlastBrowser] closed '{}'\nklastos> ",
            self.current_target
        ));
        ctx.exit_self();
    }

    fn apply_loaded_payload(
        &mut self,
        source: &str,
        content_type_header: Option<&str>,
        raw_bytes: &[u8],
        ctx: &mut Context<'_>,
    ) {
        let base_url = if source.contains("://") || source.starts_with("about:") {
            String::from(source)
        } else {
            local_path_to_file_url(source)
        };

        let effective_ct = if source.ends_with(".md") || source.ends_with(".markdown") {
            Some("text/markdown")
        } else if source.ends_with(".txt") {
            Some("text/plain")
        } else if source.ends_with(".gmi") || source.ends_with(".gemini") {
            Some("text/gemini")
        } else {
            content_type_header
        };

        let mut parsed = parse_document(raw_bytes, &base_url, effective_ct, &ParseOptions::default());

        // Normalize any `file:///...` links back to canonical `/...` FAT32 paths and rewrite HTTP(S) links.
        for link in &mut parsed.links {
            if let Some(local) = link.href.strip_prefix("file://") {
                link.href = normalize_path(local);
            } else if link.href.starts_with("http://") || link.href.starts_with("https://") {
                link.href = rewrite_url(&link.href);
            }
        }

        let fallback_title = source.rsplit('/').find(|s| !s.is_empty()).unwrap_or(source);
        if parsed.title.trim().is_empty() || parsed.title == base_url {
            parsed.title = String::from(fallback_title);
        }

        self.doc = parsed;
        self.scroll_row = 0;
        self.selected_link = None;
        self.rebuild_layout();
        self.sync_window_title(ctx);

        let total_lines = self
            .cached_layout
            .as_ref()
            .map_or(0, |l| l.total_lines);
        let link_cnt = self.doc.links.len();
        self.status_msg = format!(
            "{link_cnt} links │ j/k: scroll │ Tab/g <n>: link │ b: back │ s: save .md │ q: quit"
        );
        ctx.emit_console(format!(
            "[KlastBrowser] rendered '{}' — title=\"{}\" ({link_cnt} links, {total_lines} lines)\n",
            self.current_target, self.doc.title,
        ));
    }

    fn commit_pending_esc(&mut self) {
        if self.pending_esc_us.take().is_some() && self.prompt_mode != PromptMode::None {
            self.prompt_mode = PromptMode::None;
            self.prompt_buf.clear();
            self.gui_dirty = true;
        }
    }

    fn handle_rx_byte(&mut self, byte: u8, ctx: &mut Context<'_>) {
        if self.pending_esc_us.is_some() {
            if byte == b'[' || byte == b'O' {
                self.pending_esc_us = None;
                self.csi_state = CsiState::InBracket;
                self.csi_digits = 0;
                return;
            }
            self.commit_pending_esc();
        }

        if self.csi_state == CsiState::InBracket {
            if byte.is_ascii_digit() {
                self.csi_digits = self
                    .csi_digits
                    .saturating_mul(10)
                    .saturating_add((byte - b'0') as u32);
                return;
            }
            if (0x40..=0x7E).contains(&byte) {
                let param = self.csi_digits;
                self.csi_state = CsiState::None;
                self.csi_digits = 0;
                let page = self.visible_rows().saturating_sub(2).max(1);
                match byte {
                    b'A' => {
                        self.scroll_row = self.scroll_row.saturating_sub(2);
                        self.rebuild_layout();
                    }
                    b'B' => {
                        self.scroll_row = self.scroll_row.saturating_add(2);
                        self.rebuild_layout();
                    }
                    b'H' => {
                        self.scroll_row = 0;
                        self.rebuild_layout();
                    }
                    b'F' => {
                        self.scroll_row = usize::MAX;
                        self.rebuild_layout();
                    }
                    b'Z' => {
                        // Shift+Tab: select previous link
                        let n = self.doc.links.len();
                        if n > 0 {
                            let prev = match self.selected_link {
                                Some(idx) if idx > 1 => idx - 1,
                                _ => n,
                            };
                            self.selected_link = Some(prev);
                            self.scroll_link_into_view(prev);
                        }
                    }
                    b'~' => {
                        if param == 5 {
                            self.scroll_row = self.scroll_row.saturating_sub(page);
                            self.rebuild_layout();
                        } else if param == 6 {
                            self.scroll_row = self.scroll_row.saturating_add(page);
                            self.rebuild_layout();
                        }
                    }
                    _ => {}
                }
            }
            return;
        }

        if byte == 0x1B {
            self.pending_esc_us = Some(ctx.now_micros());
            return;
        }

        if byte == b'\n' && self.last_was_cr {
            self.last_was_cr = false;
            return;
        }
        self.last_was_cr = byte == b'\r';

        if self.prompt_mode != PromptMode::None {
            self.handle_prompt_byte(byte, ctx);
            return;
        }

        let page = self.visible_rows().saturating_sub(2).max(1);
        match byte {
            b'j' => {
                self.scroll_row = self.scroll_row.saturating_add(2);
                self.rebuild_layout();
            }
            b'k' => {
                self.scroll_row = self.scroll_row.saturating_sub(2);
                self.rebuild_layout();
            }
            b' ' | b'd' | 0x06 => {
                self.scroll_row = self.scroll_row.saturating_add(page);
                self.rebuild_layout();
            }
            b'u' | 0x02 => {
                self.scroll_row = self.scroll_row.saturating_sub(page);
                self.rebuild_layout();
            }
            b'G' => {
                self.scroll_row = usize::MAX;
                self.rebuild_layout();
            }
            b'\t' => {
                let n = self.doc.links.len();
                if n > 0 {
                    let next = match self.selected_link {
                        Some(idx) if idx < n => idx + 1,
                        _ => 1,
                    };
                    self.selected_link = Some(next);
                    self.scroll_link_into_view(next);
                }
            }
            b'\r' | b'\n' => {
                if let Some(sel) = self.selected_link
                    && let Some(entry) = self.doc.links.get(sel.saturating_sub(1))
                {
                    let target = entry.href.clone();
                    self.navigate_to(target, true, ctx);
                }
            }
            b'g' => {
                self.prompt_mode = PromptMode::GotoLink;
                self.prompt_buf.clear();
                self.gui_dirty = true;
            }
            b'o' => {
                self.prompt_mode = PromptMode::OpenTarget;
                self.prompt_buf.clear();
                self.gui_dirty = true;
            }
            b'b' | 0x08 | 0x7F => {
                if let Some(prev) = self.history.pop() {
                    self.navigate_to(prev, false, ctx);
                } else {
                    self.status_msg = String::from("Back history is empty");
                    self.gui_dirty = true;
                }
            }
            b's' => {
                self.save_current_as_markdown(ctx);
            }
            b'r' => {
                let cur = self.current_target.clone();
                self.navigate_to(cur, false, ctx);
            }
            b'q' | 0x03 => {
                self.close_browser(ctx);
            }
            _ => {}
        }
    }

    fn handle_prompt_byte(&mut self, byte: u8, ctx: &mut Context<'_>) {
        match byte {
            b'\r' | b'\n' => {
                let mode = self.prompt_mode;
                let arg = String::from(self.prompt_buf.trim());
                self.prompt_mode = PromptMode::None;
                self.prompt_buf.clear();
                self.gui_dirty = true;

                match mode {
                    PromptMode::GotoLink => {
                        if arg.is_empty() {
                            return;
                        }
                        if arg == "g" {
                            self.scroll_row = 0;
                            self.rebuild_layout();
                            return;
                        }
                        match arg.parse::<usize>() {
                            Ok(num) if num >= 1 && num <= self.doc.links.len() => {
                                let raw_href = self.doc.links[num - 1].href.clone();
                                let resolved = resolve_href(&self.current_target, &raw_href)
                                    .unwrap_or(raw_href);
                                self.navigate_to(resolved, true, ctx);
                            }
                            _ => {
                                self.status_msg = format!(
                                    "Invalid link #[{arg}] (page has {} links)",
                                    self.doc.links.len()
                                );
                            }
                        }
                    }
                    PromptMode::OpenTarget => {
                        if !arg.is_empty() {
                            self.navigate_to(arg, true, ctx);
                        }
                    }
                    PromptMode::None => {}
                }
            }
            0x08 | 0x7F => {
                if self.prompt_buf.pop().is_none() {
                    self.prompt_mode = PromptMode::None;
                }
                self.gui_dirty = true;
            }
            0x03 => {
                self.prompt_buf.clear();
                self.prompt_mode = PromptMode::None;
                self.gui_dirty = true;
            }
            0x20..=0x7E if self.prompt_buf.len() < 120 => {
                if self.prompt_mode == PromptMode::GotoLink
                    && self.prompt_buf.is_empty()
                    && byte == b'g'
                {
                    self.prompt_mode = PromptMode::None;
                    self.scroll_row = 0;
                    self.rebuild_layout();
                    return;
                }
                if self.prompt_mode == PromptMode::GotoLink
                    && self.prompt_buf.is_empty()
                    && byte == b' '
                {
                    return;
                }
                self.prompt_buf.push(byte as char);
                self.gui_dirty = true;
            }
            _ => {}
        }
    }

    fn flush_gui_if_dirty(&mut self, ctx: &mut Context<'_>) {
        if !self.gui_dirty {
            return;
        }
        let (Some(win_id), Some(comp_id)) =
            (self.window_id, ctx.lookup_actor(COMPOSITOR_ACTOR_NAME))
        else {
            return;
        };
        if self.win_w < 96 || self.win_h < 64 {
            return;
        }

        let vp = self.body_viewport();
        let layout = layout_document(&self.doc, vp, self.scroll_row, self.selected_link);
        self.scroll_row = layout.clamped_scroll;

        let w = self.win_w;
        let h = self.win_h;
        let mut dl = DrawList::with_capacity(layout.ops.len() + 24);
        dl.clear(BR_BG);

        // 1. Top Browser Address & Security Badge Bar
        dl.fill_rect(Rect::new(0, 0, w, ADDR_BAR_H), BR_ADDR_BG);
        dl.fill_rect(Rect::new(0, ADDR_BAR_H - 1, w, 1), BR_ADDR_BORDER);

        let (sec_badge, sec_bg) = if self.is_local_file {
            (" FAT32 ", BR_BADGE_LOCAL_BG)
        } else if self.used_tls13 {
            (" TLS 1.3 ", BR_BADGE_TLS_BG)
        } else {
            (" HTTP ", BR_BADGE_HTTP_BG)
        };
        let sec_w = (sec_badge.len() as u32) * FONT_WIDTH;
        dl.fill_rect(Rect::new(6, 3, sec_w, 19), sec_bg);
        dl.draw_text(6, 5, sec_badge, BR_TEXT_BRIGHT, None);

        let hist_str = format!("[Back:{}]", self.history.len());
        let hist_w = (hist_str.len() as u32) * FONT_WIDTH;
        let hist_x = w.saturating_sub(hist_w + 8);
        if hist_x > sec_w + 48 {
            dl.draw_text(hist_x, 5, hist_str, BR_MUTED_FG, None);
        }

        let url_x = 6 + sec_w + 8;
        let url_avail_cols = (hist_x.saturating_sub(url_x + 8) / FONT_WIDTH) as usize;
        if url_avail_cols > 4 {
            let shown_url: String = self.current_target.chars().take(url_avail_cols).collect();
            dl.draw_text(url_x, 5, shown_url, BR_TEXT_BRIGHT, None);
        }

        // 2. Translate `klast-core` `RenderOp` stream directly into `DrawList` primitives
        let pad_x = 10u32;
        let body_y = ADDR_BAR_H + 4;
        let body_w = vp.width;
        let mut code_box_ranges: Vec<(u32, u32)> = Vec::new();
        let mut cursor_x = pad_x;
        let mut cursor_y = body_y;

        for op in &layout.ops {
            match op {
                RenderOp::SetCursor { x, y } => {
                    cursor_x = pad_x.saturating_add(*x);
                    cursor_y = body_y.saturating_add(*y);
                }
                RenderOp::DrawBox {
                    x,
                    y,
                    width,
                    height,
                    kind,
                } => {
                    let sy = body_y.saturating_add(*y);
                    match kind {
                        BoxKind::CodeBlock => {
                            let bx = pad_x.saturating_sub(4).saturating_add(*x);
                            let bw = width.saturating_add(8).min(w.saturating_sub(bx));
                            dl.fill_rect(Rect::new(bx, sy, bw, *height), BR_CODE_BG);
                            dl.fill_rect(Rect::new(bx, sy, 2, *height), BR_CODE_BORDER);
                            code_box_ranges.push((sy, sy.saturating_add(*height)));
                        }
                        BoxKind::QuoteBar => {
                            let bx = pad_x.saturating_add(*x);
                            let bw = body_w.saturating_sub(*x);
                            dl.fill_rect(Rect::new(bx, sy, bw, *height), BR_QUOTE_BG);
                            dl.fill_rect(Rect::new(bx, sy, 3, *height), BR_QUOTE_BAR);
                        }
                        BoxKind::TableFrame => {
                            let bx = pad_x.saturating_sub(2).saturating_add(*x);
                            let bw = width.saturating_add(4).min(w.saturating_sub(bx));
                            dl.fill_rect(Rect::new(bx, sy, bw, *height), BR_QUOTE_BG);
                            dl.draw_border(Rect::new(bx, sy, bw, *height), BR_STATUS_BORDER);
                        }
                        BoxKind::FormField => {
                            let bx = pad_x.saturating_add(*x);
                            dl.fill_rect(Rect::new(bx, sy, *width, *height), BR_ADDR_BG);
                            dl.draw_border(Rect::new(bx, sy, *width, *height), BR_ADDR_BORDER);
                        }
                    }
                }
                RenderOp::DrawRule { x, y, width } => {
                    let rx = pad_x.saturating_add(*x);
                    let ry = body_y.saturating_add(*y).saturating_add(FONT_HEIGHT / 2);
                    dl.fill_rect(Rect::new(rx, ry, *width, 1), BR_ADDR_BORDER);
                }
                RenderOp::DrawText {
                    x,
                    y,
                    width,
                    text,
                    style,
                } => {
                    let sx = if *x == 0 && cursor_x > pad_x {
                        pad_x.saturating_add(*x)
                    } else {
                        pad_x.saturating_add(*x)
                    };
                    let sy = body_y.saturating_add(*y);
                    let _ = cursor_y;

                    if matches!(style.role, TextRole::Heading(1)) && *x == 0 {
                        let bx = pad_x.saturating_sub(4);
                        let bw = body_w.saturating_add(8).min(w.saturating_sub(bx));
                        dl.fill_rect(Rect::new(bx, sy, bw, FONT_HEIGHT), BR_H1_BG);
                    }

                    let in_code_block = code_box_ranges
                        .iter()
                        .any(|&(y0, y1)| sy >= y0 && sy < y1);

                    let (fg, bg) = match style.role {
                        TextRole::Heading(1) => (BR_H1_FG, None),
                        TextRole::Heading(2) => (BR_H2_FG, None),
                        TextRole::Heading(_) => (BR_H3_FG, None),
                        TextRole::Code => (
                            BR_CODE_FG,
                            if in_code_block {
                                None
                            } else {
                                Some(BR_INLINE_CODE_BG)
                            },
                        ),
                        TextRole::Quote => (BR_QUOTE_FG, None),
                        TextRole::ListMarker => (BR_H1_FG, None),
                        TextRole::TableHeader => (BR_TEXT_BRIGHT, None),
                        TextRole::Muted => (BR_MUTED_FG, None),
                        TextRole::FormControl => (BR_LINK_IDX_FG, None),
                        TextRole::Body => (
                            if style.bold {
                                BR_TEXT_BRIGHT
                            } else {
                                BR_TEXT_FG
                            },
                            None,
                        ),
                    };

                    if !text.is_empty() {
                        dl.draw_text(sx, sy, text.clone(), fg, bg);
                    }
                    if style.underline && *width > 0 {
                        dl.fill_rect(
                            Rect::new(sx, sy.saturating_add(FONT_HEIGHT - 2), *width, 1),
                            fg,
                        );
                    }
                    if style.strikethrough && *width > 0 {
                        dl.fill_rect(
                            Rect::new(sx, sy.saturating_add(FONT_HEIGHT / 2), *width, 1),
                            BR_MUTED_FG,
                        );
                    }
                }
                RenderOp::DrawLink {
                    x,
                    y,
                    width,
                    index: _,
                    text,
                    href: _,
                    selected,
                } => {
                    let sx = pad_x.saturating_add(*x);
                    let sy = body_y.saturating_add(*y);
                    let link_fg = if *selected { BR_TEXT_BRIGHT } else { BR_LINK_FG };
                    let link_bg = if *selected { Some(BR_PROMPT_BG) } else { None };

                    if text.starts_with('[')
                        && let Some(close_idx) = text.find(']')
                    {
                        let badge = &text[..=close_idx];
                        let rest = &text[close_idx + 1..];
                        let badge_px = (badge.chars().count() as u32) * FONT_WIDTH;
                        let badge_bg = if *selected {
                            BR_PROMPT_BG
                        } else {
                            BR_LINK_IDX_BG
                        };
                        dl.draw_text(sx, sy, String::from(badge), BR_LINK_IDX_FG, Some(badge_bg));
                        if !rest.is_empty() {
                            dl.draw_text(
                                sx.saturating_add(badge_px),
                                sy,
                                String::from(rest),
                                link_fg,
                                link_bg,
                            );
                        }
                    } else if !text.is_empty() {
                        dl.draw_text(sx, sy, text.clone(), link_fg, link_bg);
                    }

                    if *selected && *width > 0 {
                        dl.fill_rect(
                            Rect::new(sx, sy.saturating_add(FONT_HEIGHT - 2), *width, 1),
                            BR_LINK_IDX_FG,
                        );
                    }
                }
            }
        }

        // 3. Bottom Navigation / Link Prompt Status Bar
        let status_y = h.saturating_sub(STATUS_BAR_H);
        dl.fill_rect(Rect::new(0, status_y, w, STATUS_BAR_H), BR_STATUS_BG);
        dl.fill_rect(Rect::new(0, status_y, w, 1), BR_STATUS_BORDER);

        let vis_rows = vp.rows();
        let total_lines = layout.total_lines.max(1);
        let pct = (((self.scroll_row + vis_rows).min(total_lines)) * 100) / total_lines;
        let pct_str = format!("{pct:>3}%");
        let pct_w = (pct_str.len() as u32) * FONT_WIDTH;
        let pct_x = w.saturating_sub(pct_w + 8);
        dl.draw_text(pct_x, status_y + 3, pct_str, BR_H1_FG, None);

        let avail_cols = (pct_x.saturating_sub(14) / FONT_WIDTH) as usize;
        match self.prompt_mode {
            PromptMode::GotoLink => {
                let p = format!(
                    " FOLLOW LINK # (1..{}): {}█",
                    self.doc.links.len(),
                    self.prompt_buf
                );
                let clipped: String = p.chars().take(avail_cols).collect();
                dl.fill_rect(
                    Rect::new(0, status_y + 1, pct_x.saturating_sub(4), STATUS_BAR_H - 1),
                    BR_PROMPT_BG,
                );
                dl.draw_text(6, status_y + 3, clipped, BR_TEXT_BRIGHT, None);
            }
            PromptMode::OpenTarget => {
                let p = format!(" OPEN URL / PATH: {}█", self.prompt_buf);
                let clipped: String = p.chars().take(avail_cols).collect();
                dl.fill_rect(
                    Rect::new(0, status_y + 1, pct_x.saturating_sub(4), STATUS_BAR_H - 1),
                    BR_PROMPT_BG,
                );
                dl.draw_text(6, status_y + 3, clipped, BR_TEXT_BRIGHT, None);
            }
            PromptMode::None => {
                let status_line = if let Some(sel) = self.selected_link
                    && let Some(lnk) = self.doc.links.get(sel.saturating_sub(1))
                {
                    format!("[{}] {} -> {} (Enter: follow)", lnk.index, lnk.text, lnk.href)
                } else {
                    self.status_msg.clone()
                };
                let clipped: String = status_line.chars().take(avail_cols).collect();
                let fg = if status_line.starts_with("error:")
                    || status_line.starts_with("Invalid")
                {
                    BR_WARN_FG
                } else if self.selected_link.is_some() {
                    BR_LINK_FG
                } else {
                    BR_MUTED_FG
                };
                dl.draw_text(8, status_y + 3, clipped, fg, None);
            }
        }

        self.cached_layout = Some(layout);

        if ctx
            .send(
                comp_id,
                Message::SubmitDrawList {
                    window_id: win_id,
                    draw_list: dl,
                },
            )
            .is_ok()
        {
            self.gui_dirty = false;
        }
    }
}

impl Actor for KlastBrowserActor {
    fn name(&self) -> &'static str {
        BROWSER_ACTOR_NAME
    }

    fn handle(&mut self, msg: Message, ctx: &mut Context<'_>) {
        match msg {
            Message::Bootstrap => {
                if let Some(comp_id) = ctx.lookup_actor(COMPOSITOR_ACTOR_NAME) {
                    let _ = ctx.send(
                        comp_id,
                        Message::CreateWindow {
                            owner: ctx.self_id(),
                            title: self.window_title(),
                            accepts_input: true,
                        },
                    );
                }
                let initial = self.current_target.clone();
                self.navigate_to(initial, false, ctx);
            }

            Message::Tick { .. } => {
                if let Some(esc_us) = self.pending_esc_us
                    && ctx.now_micros().wrapping_sub(esc_us) >= ESC_DISAMBIG_US
                {
                    self.commit_pending_esc();
                }
            }

            Message::WindowCreated {
                window_id,
                content_width,
                content_height,
                focused,
            } => {
                self.window_id = Some(window_id);
                self.win_w = content_width;
                self.win_h = content_height;
                self.win_focused = focused;
                self.sync_window_title(ctx);
                self.rebuild_layout();
            }

            Message::WindowResized {
                window_id,
                content_width,
                content_height,
                focused,
            } => {
                if self.window_id == Some(window_id) {
                    self.win_w = content_width;
                    self.win_h = content_height;
                    self.win_focused = focused;
                    self.rebuild_layout();
                }
            }

            Message::WindowClosed { window_id } => {
                if self.window_id == Some(window_id) {
                    self.window_id = None;
                    ctx.emit_console(format!(
                        "[KlastBrowser] closed '{}'\nklastos> ",
                        self.current_target
                    ));
                    ctx.exit_self();
                }
            }

            Message::HttpFetchResponse { request_id, result } => {
                if self
                    .active_http_req
                    .as_ref()
                    .is_some_and(|(id, _)| *id == request_id)
                {
                    let (_, url) = self.active_http_req.take().unwrap();
                    match result {
                        Ok(resp) => {
                            self.used_tls13 = resp.used_tls13;
                            let ct_hdr = resp
                                .headers
                                .iter()
                                .find(|(k, _)| k.eq_ignore_ascii_case("content-type"))
                                .map(|(_, v)| v.as_str());
                            self.apply_loaded_payload(&url, ct_hdr, &resp.body, ctx);
                        }
                        Err(err) => {
                            let target_line = format!("Target: {url}");
                            self.doc = make_status_document(
                                "Network Error",
                                "Failed to Load Remote Page",
                                &target_line,
                                Some(&err),
                            );
                            self.rebuild_layout();
                            self.status_msg = format!("error: {err}");
                            ctx.emit_console(format!("[KlastBrowser] error: {err}\n"));
                        }
                    }
                }
            }

            Message::StorageResponse(event) => {
                let op = core::mem::replace(&mut self.pending_storage, PendingStorageOp::None);
                match (op, event) {
                    (PendingStorageOp::LoadPage { target }, StorageEvent::FileData { data, .. }) => {
                        self.apply_loaded_payload(&target, None, &data, ctx);
                    }
                    (PendingStorageOp::LoadPage { target }, StorageEvent::Error { message }) => {
                        let detail = format!("Could not read '{target}': {message}");
                        self.doc = make_status_document(
                            "File Not Found",
                            "Local FAT32 File Error",
                            &detail,
                            None,
                        );
                        self.rebuild_layout();
                        self.status_msg = format!("error: {message}");
                        ctx.emit_console(format!("[KlastBrowser] error: {message}\n"));
                    }
                    (
                        PendingStorageOp::EnsureBookmarksDir { slug_path, payload },
                        StorageEvent::Ok { .. } | StorageEvent::Error { .. },
                    ) => {
                        if let Some(storage_id) = ctx.lookup_actor(STORAGE_ACTOR_NAME) {
                            self.pending_storage = PendingStorageOp::WriteBookmark {
                                slug_path: slug_path.clone(),
                            };
                            let _ = ctx.send(
                                storage_id,
                                Message::StorageRequest {
                                    reply_to: ctx.self_id(),
                                    cmd: StorageCmd::WriteFile {
                                        path: slug_path,
                                        data: payload,
                                        append: false,
                                    },
                                },
                            );
                        }
                    }
                    (
                        PendingStorageOp::WriteBookmark { slug_path },
                        StorageEvent::Ok { message },
                    ) => {
                        self.status_msg = format!("Saved Markdown -> '{slug_path}'");
                        self.gui_dirty = true;
                        ctx.emit_console(format!(
                            "[KlastBrowser] saved Markdown -> '{slug_path}' ({message})\n"
                        ));
                    }
                    (
                        PendingStorageOp::WriteBookmark { .. },
                        StorageEvent::Error { message },
                    ) => {
                        self.status_msg = format!("error: bookmark save failed: {message}");
                        self.gui_dirty = true;
                        ctx.emit_console(format!(
                            "[KlastBrowser] error saving bookmark: {message}\n"
                        ));
                    }
                    _ => {}
                }
            }

            Message::SerialRx(byte) => {
                self.handle_rx_byte(byte, ctx);
            }

            Message::Ping {
                reply_to,
                seq,
                sent_ticks,
            } => {
                let _ = ctx.send(
                    reply_to,
                    Message::Pong {
                        from: ctx.self_id(),
                        seq,
                        sent_ticks,
                    },
                );
            }

            Message::ConsoleWrite(_)
            | Message::Pong { .. }
            | Message::QueryTelemetry { .. }
            | Message::TelemetryResponse { .. }
            | Message::KernelStatsSnapshot { .. }
            | Message::CreateWindow { .. }
            | Message::SetWindowTitle { .. }
            | Message::SubmitDrawList { .. }
            | Message::WmCommand { .. }
            | Message::WmResponse { .. }
            | Message::WmQueryState { .. }
            | Message::WmStateResponse { .. }
            | Message::NetQueryStatus { .. }
            | Message::NetStatusResponse(_)
            | Message::NetSetEpoch { .. }
            | Message::NetSyncNtp { .. }
            | Message::NetIcmpPing { .. }
            | Message::NetCommandResponse { .. }
            | Message::HttpFetchRequest { .. }
            | Message::StorageRequest { .. }
            | Message::StoragePumpBlob
            | Message::FirmwareQueryStatus { .. } => {}

            Message::SystemControl(klastos_kernel::SystemCmd::PrepareShutdown) => {
                if let Some(win_id) = self.window_id.take()
                    && let Some(comp_id) = ctx.lookup_actor(COMPOSITOR_ACTOR_NAME)
                {
                    let _ = ctx.send(
                        comp_id,
                        Message::WmCommand {
                            reply_to: None,
                            action: WmAction::CloseWindow(win_id),
                        },
                    );
                }
                ctx.exit_self();
                return;
            }

            Message::TerminateActor { reply_to, reason } => {
                if let Some(win_id) = self.window_id.take()
                    && let Some(comp_id) = ctx.lookup_actor(COMPOSITOR_ACTOR_NAME)
                {
                    let _ = ctx.send(
                        comp_id,
                        Message::WmCommand {
                            reply_to: None,
                            action: WmAction::CloseWindow(win_id),
                        },
                    );
                }
                if let Some(req) = reply_to {
                    let _ = ctx.send(
                        req,
                        Message::ScriptExited {
                            from: ctx.self_id(),
                            summary: Some(format!(
                                "[killed {} (klast) — {reason}]\n",
                                ctx.self_id()
                            )),
                        },
                    );
                }
                ctx.exit_self();
                return;
            }

            _ => {}
        }

        self.flush_gui_if_dirty(ctx);
    }
}
