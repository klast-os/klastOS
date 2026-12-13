// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! `KlastBrowserActor`: native `#![no_std]` port of the `klast` distraction-free web & Markdown
//! engine integrated as a first-class KlastOS window actor.
//!
//! Features:
//! - Semantic [`DomNode`] AST and streaming single-pass HTML & Markdown parsers (`<h1>`–`<h3>`,
//!   `<p>`, `<a href="...">`, `<ul>`/`<li>`, `<blockquote>`, `<pre>`/`<code>`), automatically
//!   stripping `<script>`, `<style>`, and common tracking / cookie-consent banner subtrees.
//! - Privacy-preserving smart URL rewriter ([`rewrite_url`]) stripping `utm_*`, `fbclid`, `gclid`,
//!   and related tracking parameters while rewriting bloated frontends (`en.wikipedia.org` ->
//!   `en.m.wikipedia.org`, `reddit.com` -> `old.reddit.com`).
//! - Multi-span graphical [`DrawList`] layout engine rendering headings, code blocks, quotes, and
//!   numbered `[1]`, `[2]` hyperlink badges into a tiled/monocle `CompositorActor` window.
//! - Keyboard navigation: `j`/`k`, `PageUp`/`PageDown`, `g <num>` (follow numbered link),
//!   `b` (back history), `s` (export page as clean Markdown to `/bookmarks/<slug>.md` via
//!   `StorageActor`), `o` (open URL/path), and `q` (close window).

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt::Write as _;

use klastos_gfx::{FONT_HEIGHT, FONT_WIDTH, Rect};
use klastos_kernel::{
    Actor, Context, DrawList, Message, StorageCmd, StorageEvent, WindowId, WmAction,
};

use crate::compositor::COMPOSITOR_ACTOR_NAME;
use crate::http::{ActorHttpClient, HttpClient as _, ParsedUrl};
use crate::storage::STORAGE_ACTOR_NAME;

/// Canonical actor name reported by [`KlastBrowserActor`] in `ps` and `top`.
pub const BROWSER_ACTOR_NAME: &str = "klast";

/// Default local landing file opened when `klast` is launched without arguments.
pub const DEFAULT_START_TARGET: &str = "/bookmarks.md";

const ADDR_BAR_H: u32 = 26;
const STATUS_BAR_H: u32 = 22;
const ESC_DISAMBIG_US: u64 = 40_000;

// KlastBrowser Midnight Reader Palette (`0x00RRGGBB`)
const BR_BG: u32 = 0x080D17;
const BR_ADDR_BG: u32 = 0x0F1C30;
const BR_ADDR_BORDER: u32 = 0x1E3A5F;
const BR_STATUS_BG: u32 = 0x0D1626;
const BR_STATUS_BORDER: u32 = 0x1E293B;

const BR_BADGE_TLS_BG: u32 = 0x15803D;
const BR_BADGE_HTTP_BG: u32 = 0x0369A1;
const BR_BADGE_LOCAL_BG: u32 = 0xB45309;
const BR_PROMPT_BG: u32 = 0x4338CA;

const BR_H1_FG: u32 = 0x38BDF8;
const BR_H1_BG: u32 = 0x0E1E34;
const BR_H2_FG: u32 = 0x7DD3FC;
const BR_H3_FG: u32 = 0xA5B4FC;
const BR_TEXT_FG: u32 = 0xE2E8F0;
const BR_TEXT_BRIGHT: u32 = 0xF8FAFC;
const BR_MUTED_FG: u32 = 0x94A3B8;
const BR_LINK_FG: u32 = 0x38BDF8;
const BR_LINK_IDX_FG: u32 = 0xFBBF24;
const BR_LINK_IDX_BG: u32 = 0x261D0A;
const BR_QUOTE_BAR: u32 = 0x6366F1;
const BR_QUOTE_BG: u32 = 0x0D1426;
const BR_QUOTE_FG: u32 = 0xCBD5E1;
const BR_CODE_BG: u32 = 0x050911;
const BR_CODE_BORDER: u32 = 0x1E293B;
const BR_CODE_FG: u32 = 0x86EFAC;
const BR_INLINE_CODE_BG: u32 = 0x152236;
const BR_WARN_FG: u32 = 0xF87171;

/// Semantic AST node produced by the `klast` HTML and Markdown parsers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomNode {
    /// Root document container holding block-level children.
    Document(Vec<DomNode>),
    /// Section heading (`level` in `1..=3` corresponding to `<h1>`–`<h3>` or `#`–`###`).
    Heading {
        /// Heading rank (`1`, `2`, or `3`).
        level: u8,
        /// Inline child spans.
        children: Vec<DomNode>,
    },
    /// Standard text paragraph (`<p>`).
    Paragraph(Vec<DomNode>),
    /// Unordered list (`<ul>` / `<ol>`) containing [`DomNode::ListItem`] entries.
    UnorderedList(Vec<DomNode>),
    /// Individual list bullet item (`<li>` / `- ...`).
    ListItem(Vec<DomNode>),
    /// Quoted callout block (`<blockquote>` / `> ...`).
    Blockquote(Vec<DomNode>),
    /// Preformatted monospace code block (`<pre>` / fenced ```` ``` ````).
    CodeBlock(String),
    /// Inline monospace code span (`<code>` / `` `...` ``).
    InlineCode(String),
    /// Navigable hyperlink (`<a href="...">` / `[label](href)`).
    Link {
        /// Raw or rewritten target URL or relative path.
        href: String,
        /// Visible inline link label nodes.
        children: Vec<DomNode>,
    },
    /// Decoded plain-text run.
    Text(String),
}

/// Complete parsed page containing an extracted title and root [`DomNode`] tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedDocument {
    /// Human-readable document title (from `<title>`, first `<h1>`, or filename).
    pub title: String,
    /// Root [`DomNode::Document`] AST node.
    pub root: DomNode,
}

/// Tracking query parameter names stripped by [`rewrite_url`].
const TRACKING_PARAMS: &[&str] = &[
    "fbclid",
    "gclid",
    "dclid",
    "msclkid",
    "twclid",
    "yclid",
    "mc_cid",
    "mc_eid",
    "igshid",
    "si",
    "_hsenc",
    "_hsmi",
    "oly_anon_id",
    "oly_enc_id",
    "vero_id",
    "spm",
    "ref_src",
    "ref_url",
];

/// Substrings in HTML `id` / `class` attributes that identify cookie banners & ad trackers.
const COOKIE_TRACKER_PATTERNS: &[&str] = &[
    "cookie-banner",
    "cookie_banner",
    "cookiebanner",
    "cookie-consent",
    "cookieconsent",
    "cookiebot",
    "onetrust",
    "gdpr-banner",
    "gdpr_banner",
    "cc-banner",
    "cc-window",
    "consent-banner",
    "privacy-banner",
    "ad-banner",
    "ad_banner",
    "tracker-pixel",
    "newsletter-popup",
];

fn is_tracking_param(key_lower: &str) -> bool {
    key_lower.starts_with("utm_") || TRACKING_PARAMS.contains(&key_lower)
}

fn rewrite_host(host: &str) -> String {
    let lower = host.to_ascii_lowercase();
    match lower.as_str() {
        "reddit.com" | "www.reddit.com" | "new.reddit.com" | "m.reddit.com" => {
            return String::from("old.reddit.com");
        }
        "wikipedia.org" | "www.wikipedia.org" => {
            return String::from("en.m.wikipedia.org");
        }
        _ => {}
    }

    if let Some(lang) = lower.strip_suffix(".wikipedia.org")
        && !lang.is_empty()
        && !lang.ends_with(".m")
        && !lang.contains('.')
        && lang.chars().all(|c| c.is_ascii_alphabetic() || c == '-')
    {
        return format!("{lang}.m.wikipedia.org");
    }

    String::from(host)
}

/// Applies `klast`'s smart URL rewriter:
/// 1. Rewrites heavy web frontends (`en.wikipedia.org` -> `en.m.wikipedia.org`,
///    `reddit.com` / `www.reddit.com` -> `old.reddit.com`).
/// 2. Strips tracking query parameters (`utm_*`, `fbclid`, `gclid`, `msclkid`, etc.)
///    and URL `#fragment` suffixes.
pub fn rewrite_url(raw: &str) -> String {
    let trimmed = raw.trim();
    let no_frag = match trimmed.split_once('#') {
        Some((before, _)) => before,
        None => trimmed,
    };

    let (scheme, after_scheme) = if let Some(r) = no_frag.strip_prefix("https://") {
        ("https://", r)
    } else if let Some(r) = no_frag.strip_prefix("http://") {
        ("http://", r)
    } else {
        return String::from(trimmed);
    };

    let (authority, path_and_query) = match after_scheme.find('/') {
        Some(idx) => (&after_scheme[..idx], &after_scheme[idx..]),
        None => match after_scheme.find('?') {
            Some(q_idx) => (&after_scheme[..q_idx], &after_scheme[q_idx..]),
            None => (after_scheme, "/"),
        },
    };

    let (raw_host, port_suffix) = match authority.rsplit_once(':') {
        Some((h, p)) if !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()) => {
            (h, Some(p))
        }
        _ => (authority, None),
    };
    let clean_host = rewrite_host(raw_host);

    let (path_only, query_opt) = match path_and_query.split_once('?') {
        Some((p, q)) => (if p.is_empty() { "/" } else { p }, Some(q)),
        None => (
            if path_and_query.is_empty() {
                "/"
            } else {
                path_and_query
            },
            None,
        ),
    };

    let mut clean_params: Vec<&str> = Vec::new();
    if let Some(q) = query_opt {
        for pair in q.split('&') {
            if pair.is_empty() {
                continue;
            }
            let key = pair.split('=').next().unwrap_or("");
            let key_lower = key.to_ascii_lowercase();
            if !is_tracking_param(&key_lower) {
                clean_params.push(pair);
            }
        }
    }

    let mut out = String::with_capacity(trimmed.len() + 8);
    out.push_str(scheme);
    out.push_str(&clean_host);
    if let Some(p) = port_suffix {
        out.push(':');
        out.push_str(p);
    }
    out.push_str(path_only);
    if !clean_params.is_empty() {
        out.push('?');
        for (i, param) in clean_params.iter().enumerate() {
            if i > 0 {
                out.push('&');
            }
            out.push_str(param);
        }
    }
    out
}

fn normalize_slash_path(raw: &str) -> String {
    let mut stack: Vec<&str> = Vec::new();
    for seg in raw.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                let _ = stack.pop();
            }
            s => stack.push(s),
        }
    }
    if stack.is_empty() {
        String::from("/")
    } else {
        let mut out = String::with_capacity(raw.len() + 2);
        for s in stack {
            out.push('/');
            out.push_str(s);
        }
        out
    }
}

/// Resolves a link `href` relative to `base` (either an `http(s)://` URL or a local FAT32 path),
/// passing remote URLs through [`rewrite_url`].
pub fn resolve_href(base: &str, href: &str) -> Option<String> {
    let h = href.trim();
    if h.is_empty()
        || h.starts_with('#')
        || h.starts_with("javascript:")
        || h.starts_with("mailto:")
        || h.starts_with("data:")
    {
        return None;
    }

    if h.starts_with("http://") || h.starts_with("https://") {
        return Some(rewrite_url(h));
    }

    if let Some(schemeless) = h.strip_prefix("//") {
        let scheme = if base.starts_with("http://") {
            "http://"
        } else {
            "https://"
        };
        return Some(rewrite_url(&format!("{scheme}{schemeless}")));
    }

    if let Ok(parsed_base) = ParsedUrl::parse(base) {
        let scheme = if parsed_base.https {
            "https://"
        } else {
            "http://"
        };
        let default_port = if parsed_base.https { 443 } else { 80 };
        let origin = if parsed_base.port == default_port {
            format!("{scheme}{}", parsed_base.host)
        } else {
            format!("{scheme}{}:{}", parsed_base.host, parsed_base.port)
        };

        if h.starts_with('/') {
            return Some(rewrite_url(&format!("{origin}{h}")));
        }

        let base_path_no_q = parsed_base.path.split('?').next().unwrap_or("/");
        let parent_dir = match base_path_no_q.rfind('/') {
            Some(idx) => &base_path_no_q[..=idx],
            None => "/",
        };
        let (rel_path, rel_q) = match h.split_once('?') {
            Some((p, q)) => (p, Some(q)),
            None => (h, None),
        };
        let joined = normalize_slash_path(&format!("{parent_dir}{rel_path}"));
        let full = match rel_q {
            Some(q) => format!("{origin}{joined}?{q}"),
            None => format!("{origin}{joined}"),
        };
        return Some(rewrite_url(&full));
    }

    // Local FAT32 path resolution
    if h.starts_with('/') {
        return Some(normalize_slash_path(h));
    }
    let parent = match base.rfind('/') {
        Some(0) | None => "/",
        Some(idx) => &base[..idx],
    };
    Some(normalize_slash_path(&format!("{parent}/{h}")))
}

// =============================================================================
// Streaming HTML & Markdown -> `DomNode` Parsers
// =============================================================================

fn decode_html_entities(input: &str) -> String {
    if !input.contains('&') {
        return String::from(input);
    }
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '&' {
            out.push(ch);
            continue;
        }
        let mut ent = String::new();
        let mut terminated = false;
        while let Some(&nc) = chars.peek() {
            if nc == ';' {
                chars.next();
                terminated = true;
                break;
            }
            if nc.is_whitespace() || nc == '<' || nc == '&' || ent.len() >= 12 {
                break;
            }
            ent.push(nc);
            chars.next();
        }
        if !terminated {
            out.push('&');
            out.push_str(&ent);
            continue;
        }
        match ent.as_str() {
            "amp" => out.push('&'),
            "lt" => out.push('<'),
            "gt" => out.push('>'),
            "quot" => out.push('"'),
            "apos" | "#39" | "#x27" => out.push('\''),
            "nbsp" | "#160" => out.push(' '),
            "mdash" | "#8212" => out.push('—'),
            "ndash" | "#8211" => out.push('–'),
            "bull" | "middot" => out.push('•'),
            "rarr" => out.push_str("->"),
            "larr" => out.push_str("<-"),
            "copy" => out.push_str("(c)"),
            _ if ent.starts_with("#x") || ent.starts_with("#X") => {
                if let Ok(code) = u32::from_str_radix(&ent[2..], 16)
                    && let Some(c) = char::from_u32(code)
                {
                    out.push(c);
                }
            }
            _ if ent.starts_with('#') => {
                if let Ok(code) = ent[1..].parse::<u32>()
                    && let Some(c) = char::from_u32(code)
                {
                    out.push(c);
                }
            }
            _ => {
                out.push('&');
                out.push_str(&ent);
                out.push(';');
            }
        }
    }
    out
}

fn extract_attr(raw_tag: &str, attr_name: &str) -> Option<String> {
    let lower = raw_tag.to_ascii_lowercase();
    let needle_eq = format!("{attr_name}=");
    let start = lower.find(&needle_eq)? + needle_eq.len();
    let rest = raw_tag[start..].trim_start();
    if rest.is_empty() {
        return None;
    }
    let first = rest.as_bytes()[0];
    if first == b'"' || first == b'\'' {
        let q = first as char;
        let after = &rest[1..];
        let end = after.find(q).unwrap_or(after.len());
        Some(decode_html_entities(&after[..end]))
    } else {
        let end = rest
            .find(|c: char| c.is_whitespace() || c == '>' || c == '/')
            .unwrap_or(rest.len());
        Some(decode_html_entities(&rest[..end]))
    }
}

fn is_cookie_or_tracker_tag(tag_name: &str, raw_tag_lower: &str) -> bool {
    if !matches!(
        tag_name,
        "div" | "section" | "aside" | "dialog" | "form" | "footer" | "header" | "nav"
    ) {
        return false;
    }
    COOKIE_TRACKER_PATTERNS
        .iter()
        .any(|pat| raw_tag_lower.contains(pat))
}

fn is_void_html_tag(tag_name: &str) -> bool {
    matches!(
        tag_name,
        "area" | "base" | "br" | "col" | "embed" | "hr" | "img" | "input" | "link" | "meta"
            | "param" | "source" | "track" | "wbr"
    )
}

#[derive(Debug)]
enum OpenBlock {
    Heading(u8, Vec<DomNode>),
    Paragraph(Vec<DomNode>),
    ListItem(Vec<DomNode>),
    Blockquote(Vec<DomNode>),
}

impl OpenBlock {
    fn inlines_mut(&mut self) -> &mut Vec<DomNode> {
        match self {
            Self::Heading(_, v)
            | Self::Paragraph(v)
            | Self::ListItem(v)
            | Self::Blockquote(v) => v,
        }
    }

    fn into_node(self) -> Option<DomNode> {
        match self {
            Self::Heading(level, children) => {
                if has_visible_content(&children) {
                    Some(DomNode::Heading { level, children })
                } else {
                    None
                }
            }
            Self::Paragraph(children) => {
                if has_visible_content(&children) {
                    Some(DomNode::Paragraph(children))
                } else {
                    None
                }
            }
            Self::ListItem(children) => {
                if has_visible_content(&children) {
                    Some(DomNode::ListItem(children))
                } else {
                    None
                }
            }
            Self::Blockquote(children) => {
                if has_visible_content(&children) {
                    Some(DomNode::Blockquote(children))
                } else {
                    None
                }
            }
        }
    }
}

fn has_visible_content(nodes: &[DomNode]) -> bool {
    nodes.iter().any(|n| match n {
        DomNode::Text(s) => !s.trim().is_empty(),
        DomNode::InlineCode(s) | DomNode::CodeBlock(s) => !s.is_empty(),
        DomNode::Link { children, .. }
        | DomNode::Paragraph(children)
        | DomNode::ListItem(children)
        | DomNode::Blockquote(children)
        | DomNode::Heading { children, .. } => has_visible_content(children),
        DomNode::Document(v) | DomNode::UnorderedList(v) => has_visible_content(v),
    })
}

fn push_collapsed_text(target: &mut Vec<DomNode>, raw: &str) {
    let decoded = decode_html_entities(raw);
    let mut collapsed = String::with_capacity(decoded.len());
    let mut prev_space = match target.last() {
        Some(DomNode::Text(prev)) => prev.ends_with(' ') || prev.is_empty(),
        None => true,
        _ => false,
    };

    for ch in decoded.chars() {
        if ch.is_whitespace() {
            if !prev_space {
                collapsed.push(' ');
                prev_space = true;
            }
        } else {
            collapsed.push(ch);
            prev_space = false;
        }
    }

    if collapsed.is_empty() {
        return;
    }
    if let Some(DomNode::Text(existing)) = target.last_mut() {
        existing.push_str(&collapsed);
    } else {
        target.push(DomNode::Text(collapsed));
    }
}

/// Parses an HTML document into a clean [`ParsedDocument`] [`DomNode`] AST, stripping
/// `<script>`, `<style>`, and cookie/tracking banner elements.
pub fn parse_html_to_dom(html: &str, fallback_title: &str) -> ParsedDocument {
    let bytes = html.as_bytes();
    let mut pos = 0usize;

    let mut title = String::new();
    let mut in_title = false;

    let mut blocks: Vec<DomNode> = Vec::new();
    let mut list_items: Option<Vec<DomNode>> = None;
    let mut cur_block: Option<OpenBlock> = None;
    let mut active_link: Option<(String, Vec<DomNode>)> = None;
    let mut active_code: Option<String> = None;
    let mut pre_buf: Option<String> = None;
    let mut skip_stack: Vec<String> = Vec::new();

    let flush_inline_into_block =
        |cur_block: &mut Option<OpenBlock>,
         active_link: &mut Option<(String, Vec<DomNode>)>,
         active_code: &mut Option<String>| {
            if let Some(code_txt) = active_code.take() {
                let trimmed = String::from(code_txt.trim());
                if !trimmed.is_empty() {
                    if let Some((_, link_children)) = active_link.as_mut() {
                        link_children.push(DomNode::InlineCode(trimmed));
                    } else {
                        let blk =
                            cur_block.get_or_insert_with(|| OpenBlock::Paragraph(Vec::new()));
                        blk.inlines_mut().push(DomNode::InlineCode(trimmed));
                    }
                }
            }
            if let Some((href, children)) = active_link.take()
                && has_visible_content(&children)
            {
                let blk = cur_block.get_or_insert_with(|| OpenBlock::Paragraph(Vec::new()));
                blk.inlines_mut().push(DomNode::Link { href, children });
            }
        };

    let flush_block = |cur_block: &mut Option<OpenBlock>,
                       active_link: &mut Option<(String, Vec<DomNode>)>,
                       active_code: &mut Option<String>,
                       list_items: &mut Option<Vec<DomNode>>,
                       blocks: &mut Vec<DomNode>| {
        flush_inline_into_block(cur_block, active_link, active_code);
        if let Some(open) = cur_block.take()
            && let Some(node) = open.into_node()
        {
            if matches!(node, DomNode::ListItem(_))
                && let Some(items) = list_items.as_mut()
            {
                items.push(node);
            } else {
                blocks.push(node);
            }
        }
    };

    while pos < bytes.len() {
        if bytes[pos] == b'<' {
            // Check HTML comment `<!-- ... -->`
            if html[pos..].starts_with("<!--") {
                if let Some(end_rel) = html[pos + 4..].find("-->") {
                    pos += 4 + end_rel + 3;
                } else {
                    break;
                }
                continue;
            }

            let Some(gt_rel) = html[pos + 1..].find('>') else {
                break;
            };
            let raw_tag = html[pos + 1..pos + 1 + gt_rel].trim();
            pos += 1 + gt_rel + 1;

            if raw_tag.is_empty() || raw_tag.starts_with('!') || raw_tag.starts_with('?') {
                continue;
            }

            let self_closing = raw_tag.ends_with('/');
            let raw_no_slash = raw_tag.trim_end_matches('/').trim();
            let is_closing = raw_no_slash.starts_with('/');
            let name_src = if is_closing {
                raw_no_slash[1..].trim_start()
            } else {
                raw_no_slash
            };
            let tag_name = name_src
                .split(|c: char| c.is_whitespace() || c == '/')
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();

            if tag_name.is_empty() {
                continue;
            }

            // If we are inside a skipped subtree (`<script>`, `<style>`, or cookie/tracker div):
            if !skip_stack.is_empty() {
                if is_closing {
                    if let Some(rpos) = skip_stack.iter().rposition(|t| t == &tag_name) {
                        skip_stack.truncate(rpos);
                    }
                } else if !self_closing && !is_void_html_tag(&tag_name) {
                    // Track nested matching tags so inner `</div>` doesn't close outer cookie `<div>` early.
                    if skip_stack.first().is_some_and(|root| root != "script" && root != "style")
                        && skip_stack.contains(&tag_name)
                    {
                        skip_stack.push(tag_name);
                    }
                }
                continue;
            }

            // Inside `<pre>...</pre>`, only look for `</pre>` or `<br>`, stripping inner syntax spans.
            if let Some(pbuf) = pre_buf.as_mut() {
                if is_closing && tag_name == "pre" {
                    let finished = pre_buf.take().unwrap_or_default();
                    let trimmed = String::from(finished.trim_matches('\n').trim_end());
                    if !trimmed.is_empty() {
                        blocks.push(DomNode::CodeBlock(trimmed));
                    }
                } else if tag_name == "br" {
                    pbuf.push('\n');
                }
                continue;
            }

            if !is_closing {
                if matches!(
                    tag_name.as_str(),
                    "script" | "style" | "noscript" | "svg" | "template" | "iframe" | "head_skip"
                ) {
                    if !self_closing {
                        skip_stack.push(tag_name);
                    }
                    continue;
                }
                let raw_lower = raw_no_slash.to_ascii_lowercase();
                if !self_closing && is_cookie_or_tracker_tag(&tag_name, &raw_lower) {
                    skip_stack.push(tag_name);
                    continue;
                }
            }

            match (is_closing, tag_name.as_str()) {
                (false, "title") => {
                    in_title = true;
                }
                (true, "title") => {
                    in_title = false;
                }
                (false, "h1" | "h2" | "h3" | "h4" | "h5" | "h6") => {
                    flush_block(
                        &mut cur_block,
                        &mut active_link,
                        &mut active_code,
                        &mut list_items,
                        &mut blocks,
                    );
                    let level = match tag_name.as_str() {
                        "h1" => 1,
                        "h2" => 2,
                        _ => 3,
                    };
                    cur_block = Some(OpenBlock::Heading(level, Vec::new()));
                }
                (true, "h1" | "h2" | "h3" | "h4" | "h5" | "h6") => {
                    flush_block(
                        &mut cur_block,
                        &mut active_link,
                        &mut active_code,
                        &mut list_items,
                        &mut blocks,
                    );
                }
                (false, "p") => {
                    flush_block(
                        &mut cur_block,
                        &mut active_link,
                        &mut active_code,
                        &mut list_items,
                        &mut blocks,
                    );
                    cur_block = Some(OpenBlock::Paragraph(Vec::new()));
                }
                (true, "p") => {
                    flush_block(
                        &mut cur_block,
                        &mut active_link,
                        &mut active_code,
                        &mut list_items,
                        &mut blocks,
                    );
                }
                (false, "blockquote") => {
                    flush_block(
                        &mut cur_block,
                        &mut active_link,
                        &mut active_code,
                        &mut list_items,
                        &mut blocks,
                    );
                    cur_block = Some(OpenBlock::Blockquote(Vec::new()));
                }
                (true, "blockquote") => {
                    flush_block(
                        &mut cur_block,
                        &mut active_link,
                        &mut active_code,
                        &mut list_items,
                        &mut blocks,
                    );
                }
                (false, "ul" | "ol") => {
                    flush_block(
                        &mut cur_block,
                        &mut active_link,
                        &mut active_code,
                        &mut list_items,
                        &mut blocks,
                    );
                    if let Some(prev_items) = list_items.take()
                        && !prev_items.is_empty()
                    {
                        blocks.push(DomNode::UnorderedList(prev_items));
                    }
                    list_items = Some(Vec::new());
                }
                (true, "ul" | "ol") => {
                    flush_block(
                        &mut cur_block,
                        &mut active_link,
                        &mut active_code,
                        &mut list_items,
                        &mut blocks,
                    );
                    if let Some(items) = list_items.take()
                        && !items.is_empty()
                    {
                        blocks.push(DomNode::UnorderedList(items));
                    }
                }
                (false, "li") => {
                    flush_block(
                        &mut cur_block,
                        &mut active_link,
                        &mut active_code,
                        &mut list_items,
                        &mut blocks,
                    );
                    if list_items.is_none() {
                        list_items = Some(Vec::new());
                    }
                    cur_block = Some(OpenBlock::ListItem(Vec::new()));
                }
                (true, "li") => {
                    flush_block(
                        &mut cur_block,
                        &mut active_link,
                        &mut active_code,
                        &mut list_items,
                        &mut blocks,
                    );
                }
                (false, "pre") => {
                    flush_block(
                        &mut cur_block,
                        &mut active_link,
                        &mut active_code,
                        &mut list_items,
                        &mut blocks,
                    );
                    pre_buf = Some(String::new());
                }
                (false, "code") => {
                    active_code = Some(String::new());
                }
                (true, "code") => {
                    if let Some(code_txt) = active_code.take() {
                        let trimmed = String::from(code_txt.trim());
                        if !trimmed.is_empty() {
                            if let Some((_, link_children)) = active_link.as_mut() {
                                link_children.push(DomNode::InlineCode(trimmed));
                            } else {
                                let blk = cur_block
                                    .get_or_insert_with(|| OpenBlock::Paragraph(Vec::new()));
                                blk.inlines_mut().push(DomNode::InlineCode(trimmed));
                            }
                        }
                    }
                }
                (false, "a") => {
                    if let Some((prev_href, prev_children)) = active_link.take()
                        && has_visible_content(&prev_children)
                    {
                        let blk =
                            cur_block.get_or_insert_with(|| OpenBlock::Paragraph(Vec::new()));
                        blk.inlines_mut().push(DomNode::Link {
                            href: prev_href,
                            children: prev_children,
                        });
                    }
                    if let Some(href) = extract_attr(raw_no_slash, "href")
                        && !href.trim().is_empty()
                    {
                        active_link = Some((href, Vec::new()));
                    }
                }
                (true, "a") => {
                    if let Some((href, children)) = active_link.take()
                        && has_visible_content(&children)
                    {
                        let blk =
                            cur_block.get_or_insert_with(|| OpenBlock::Paragraph(Vec::new()));
                        blk.inlines_mut().push(DomNode::Link { href, children });
                    }
                }
                (_, "br" | "div" | "section" | "article" | "main" | "tr" | "hr") => {
                    if !matches!(cur_block, Some(OpenBlock::Blockquote(_))) {
                        flush_block(
                            &mut cur_block,
                            &mut active_link,
                            &mut active_code,
                            &mut list_items,
                            &mut blocks,
                        );
                    }
                }
                _ => {}
            }
            continue;
        }

        // Plain text run up to next '<'
        let next_lt = html[pos..]
            .find('<')
            .map(|off| pos + off)
            .unwrap_or(bytes.len());
        let chunk = &html[pos..next_lt];
        pos = next_lt;

        if !skip_stack.is_empty() {
            continue;
        }

        if in_title {
            let dec = decode_html_entities(chunk);
            for w in dec.split_whitespace() {
                if !title.is_empty() {
                    title.push(' ');
                }
                title.push_str(w);
            }
            continue;
        }

        if let Some(pbuf) = pre_buf.as_mut() {
            let dec = decode_html_entities(chunk);
            for ch in dec.chars() {
                if ch != '\r' {
                    pbuf.push(ch);
                }
            }
            continue;
        }

        if let Some(cbuf) = active_code.as_mut() {
            cbuf.push_str(&decode_html_entities(chunk));
            continue;
        }

        if chunk.trim().is_empty() && cur_block.is_none() && active_link.is_none() {
            continue;
        }

        if let Some((_, link_children)) = active_link.as_mut() {
            push_collapsed_text(link_children, chunk);
        } else {
            let blk = cur_block.get_or_insert_with(|| OpenBlock::Paragraph(Vec::new()));
            push_collapsed_text(blk.inlines_mut(), chunk);
        }
    }

    flush_block(
        &mut cur_block,
        &mut active_link,
        &mut active_code,
        &mut list_items,
        &mut blocks,
    );
    if let Some(items) = list_items.take()
        && !items.is_empty()
    {
        blocks.push(DomNode::UnorderedList(items));
    }

    if title.is_empty() {
        for b in &blocks {
            if let DomNode::Heading { children, .. } = b {
                let extracted = collect_plain_text(children);
                if !extracted.is_empty() {
                    title = extracted;
                    break;
                }
            }
        }
    }
    if title.is_empty() {
        title = String::from(fallback_title);
    }

    ParsedDocument {
        title,
        root: DomNode::Document(blocks),
    }
}

fn sanitize_markdown_inline_text(raw: &str) -> String {
    let decoded = decode_html_entities(raw);
    let mut s = decoded
        .replace("🇬🇧", "[EN]")
        .replace("🇷🇴", "[RO]")
        .replace("[!TIP]", "[TIP]")
        .replace("[!NOTE]", "[NOTE]")
        .replace("[!IMPORTANT]", "[IMPORTANT]")
        .replace("[!WARNING]", "[WARNING]")
        .replace("[!CAUTION]", "[CAUTION]");

    // Strip lightweight inline formatting HTML tags while preserving inner text
    for tag in [
        "<strong>",
        "</strong>",
        "<em>",
        "</em>",
        "<summary>",
        "</summary>",
        "<p>",
        "</p>",
        "<br>",
        "<br/>",
        "<br />",
    ] {
        if s.contains(tag) {
            s = s.replace(tag, "");
        }
    }

    let mut clean = String::with_capacity(s.len());
    for ch in s.chars() {
        let code = ch as u32;
        // Skip zero-width variation selectors & supplementary decorative emoji codepoints
        // outside the 8x16 monochrome bitmap font so no stray '?' boxes appear.
        if code == 0xFE0F || code == 0x200D || code >= 0x1F000 {
            continue;
        }
        if (0x2600..=0x27BF).contains(&code) && ch != '➡' {
            continue;
        }
        clean.push(ch);
    }
    clean
}

fn extract_html_img_alt(trimmed: &str) -> Option<String> {
    let lower = trimmed.to_ascii_lowercase();
    if !lower.starts_with("<img ") && !lower.contains("<img ") {
        return None;
    }
    let idx = lower.find("alt=\"")?;
    let after = &trimmed[idx + 5..];
    let end_q = after.find('"')?;
    let alt = after[..end_q].trim();
    if alt.is_empty() {
        None
    } else {
        Some(sanitize_markdown_inline_text(alt))
    }
}

fn is_ignorable_markdown_html_line(trimmed: &str) -> bool {
    if !trimmed.starts_with('<') || !trimmed.ends_with('>') {
        return false;
    }
    let lower = trimmed.to_ascii_lowercase();
    for prefix in [
        "<div",
        "</div",
        "<picture",
        "</picture",
        "<source",
        "<table",
        "</table",
        "<tr",
        "</tr",
        "<td",
        "</td",
        "<th",
        "</th",
        "<thead",
        "</thead",
        "<tbody",
        "</tbody",
        "<details",
        "</details",
        "<a id=",
        "<!--",
    ] {
        if lower.starts_with(prefix) {
            return true;
        }
    }
    false
}

fn strip_numbered_list_prefix(trimmed: &str) -> Option<&str> {
    let dot_pos = trimmed.find(". ")?;
    if dot_pos == 0 || dot_pos > 3 {
        return None;
    }
    if trimmed[..dot_pos].chars().all(|c| c.is_ascii_digit()) {
        Some(&trimmed[dot_pos + 2..])
    } else {
        None
    }
}

fn parse_markdown_inlines(raw_line: &str) -> Vec<DomNode> {
    let normalized = raw_line
        .replace("<code>", "`")
        .replace("</code>", "`");
    let sanitized = sanitize_markdown_inline_text(&normalized);
    let line = sanitized.as_str();

    let mut nodes: Vec<DomNode> = Vec::new();
    let mut text_acc = String::new();
    let bytes = line.as_bytes();
    let mut i = 0usize;

    let flush_acc = |acc: &mut String, out: &mut Vec<DomNode>| {
        if !acc.is_empty() {
            out.push(DomNode::Text(core::mem::take(acc)));
        }
    };

    while i < bytes.len() {
        // Inline code `` `...` ``
        if bytes[i] == b'`'
            && let Some(end_rel) = line[i + 1..].find('`')
        {
            flush_acc(&mut text_acc, &mut nodes);
            let code_span = &line[i + 1..i + 1 + end_rel];
            nodes.push(DomNode::InlineCode(String::from(code_span)));
            i += 1 + end_rel + 1;
            continue;
        }

        // Markdown hyperlink `[label](href)`
        if bytes[i] == b'['
            && let Some(close_br) = line[i + 1..].find("](")
        {
            let label = &line[i + 1..i + 1 + close_br];
            let after_open_paren = i + 1 + close_br + 2;
            if let Some(close_par) = line[after_open_paren..].find(')') {
                let href = line[after_open_paren..after_open_paren + close_par].trim();
                if !href.is_empty() {
                    flush_acc(&mut text_acc, &mut nodes);
                    let label_nodes = parse_markdown_inlines(label);
                    let children = if label_nodes.is_empty() {
                        vec![DomNode::Text(String::from(href))]
                    } else {
                        label_nodes
                    };
                    nodes.push(DomNode::Link {
                        href: String::from(href),
                        children,
                    });
                    i = after_open_paren + close_par + 1;
                    continue;
                }
            }
        }

        // Strip lightweight `**` bold markers cleanly
        if line[i..].starts_with("**") {
            i += 2;
            continue;
        }

        let ch = line[i..].chars().next().unwrap_or(' ');
        text_acc.push(ch);
        i += ch.len_utf8();
    }

    flush_acc(&mut text_acc, &mut nodes);
    nodes
}

/// Parses a Markdown document into a [`ParsedDocument`] [`DomNode`] AST.
pub fn parse_markdown_to_dom(md: &str, fallback_title: &str) -> ParsedDocument {
    let mut blocks: Vec<DomNode> = Vec::new();
    let mut title = String::new();

    let mut in_fence = false;
    let mut fence_buf = String::new();
    let mut para_lines: Vec<&str> = Vec::new();
    let mut list_items: Vec<DomNode> = Vec::new();
    let mut quote_lines: Vec<&str> = Vec::new();

    let flush_para = |para_lines: &mut Vec<&str>, blocks: &mut Vec<DomNode>| {
        if !para_lines.is_empty() {
            let joined = para_lines.join(" ");
            para_lines.clear();
            let inlines = parse_markdown_inlines(joined.trim());
            if has_visible_content(&inlines) {
                blocks.push(DomNode::Paragraph(inlines));
            }
        }
    };

    let flush_list = |list_items: &mut Vec<DomNode>, blocks: &mut Vec<DomNode>| {
        if !list_items.is_empty() {
            blocks.push(DomNode::UnorderedList(core::mem::take(list_items)));
        }
    };

    let flush_quote = |quote_lines: &mut Vec<&str>, blocks: &mut Vec<DomNode>| {
        if !quote_lines.is_empty() {
            let joined = quote_lines.join(" ");
            quote_lines.clear();
            let inlines = parse_markdown_inlines(joined.trim());
            if has_visible_content(&inlines) {
                blocks.push(DomNode::Blockquote(inlines));
            }
        }
    };

    for raw_line in md.lines() {
        let line = raw_line.trim_end_matches('\r');
        let trimmed = line.trim();

        if trimmed.starts_with("```") {
            flush_para(&mut para_lines, &mut blocks);
            flush_list(&mut list_items, &mut blocks);
            flush_quote(&mut quote_lines, &mut blocks);
            if in_fence {
                in_fence = false;
                let clean = String::from(fence_buf.trim_end());
                fence_buf.clear();
                blocks.push(DomNode::CodeBlock(clean));
            } else {
                in_fence = true;
                fence_buf.clear();
            }
            continue;
        }

        if in_fence {
            if !fence_buf.is_empty() {
                fence_buf.push('\n');
            }
            fence_buf.push_str(line);
            continue;
        }

        if trimmed.is_empty() || trimmed == "---" || trimmed == "***" {
            flush_para(&mut para_lines, &mut blocks);
            flush_list(&mut list_items, &mut blocks);
            flush_quote(&mut quote_lines, &mut blocks);
            continue;
        }

        // Convert HTML `<img ... alt="...">` tags into a clean figure caption block
        if let Some(alt_caption) = extract_html_img_alt(trimmed) {
            flush_para(&mut para_lines, &mut blocks);
            flush_list(&mut list_items, &mut blocks);
            flush_quote(&mut quote_lines, &mut blocks);
            blocks.push(DomNode::Blockquote(vec![DomNode::Text(format!(
                "[Illustration: {alt_caption}]"
            ))]));
            continue;
        }

        // Skip structural GFM HTML wrapper tags (`<table>`, `<td>`, `<div ...>`, `<picture>`, `<a id=...>`, etc.)
        if is_ignorable_markdown_html_line(trimmed) {
            flush_para(&mut para_lines, &mut blocks);
            flush_list(&mut list_items, &mut blocks);
            flush_quote(&mut quote_lines, &mut blocks);
            continue;
        }

        // Headings `#`, `##`, `###`, `####`, `#####`
        if let Some(rest) = trimmed
            .strip_prefix("##### ")
            .or_else(|| trimmed.strip_prefix("#### "))
            .or_else(|| trimmed.strip_prefix("### "))
        {
            flush_para(&mut para_lines, &mut blocks);
            flush_list(&mut list_items, &mut blocks);
            flush_quote(&mut quote_lines, &mut blocks);
            blocks.push(DomNode::Heading {
                level: 3,
                children: parse_markdown_inlines(rest.trim()),
            });
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("## ") {
            flush_para(&mut para_lines, &mut blocks);
            flush_list(&mut list_items, &mut blocks);
            flush_quote(&mut quote_lines, &mut blocks);
            blocks.push(DomNode::Heading {
                level: 2,
                children: parse_markdown_inlines(rest.trim()),
            });
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("# ") {
            flush_para(&mut para_lines, &mut blocks);
            flush_list(&mut list_items, &mut blocks);
            flush_quote(&mut quote_lines, &mut blocks);
            let children = parse_markdown_inlines(rest.trim());
            if title.is_empty() {
                title = collect_plain_text(&children);
            }
            blocks.push(DomNode::Heading { level: 1, children });
            continue;
        }

        // Markdown pipe tables (`| Col1 | Col2 |`)
        if trimmed.starts_with('|') && trimmed.ends_with('|') && trimmed.len() >= 3 {
            flush_para(&mut para_lines, &mut blocks);
            flush_quote(&mut quote_lines, &mut blocks);
            let inner = &trimmed[1..trimmed.len() - 1];
            // Skip alignment divider rows like `| :--- | :---: |`
            let is_divider = inner
                .chars()
                .all(|c| matches!(c, '|' | '-' | ':' | ' ' | '\t'));
            if !is_divider {
                let cells: Vec<&str> = inner.split('|').map(str::trim).collect();
                let formatted = cells.join("  │  ");
                let children = parse_markdown_inlines(&formatted);
                if has_visible_content(&children) {
                    list_items.push(DomNode::ListItem(children));
                }
            }
            continue;
        }

        // Blockquotes `> ...`
        if let Some(q_rest) = trimmed.strip_prefix('>') {
            flush_para(&mut para_lines, &mut blocks);
            flush_list(&mut list_items, &mut blocks);
            quote_lines.push(q_rest.trim_start());
            continue;
        }

        // Unordered (`- `, `* `) or numbered (`1. `, `2. `) list items
        if let Some(li_rest) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
            .or_else(|| strip_numbered_list_prefix(trimmed))
        {
            flush_para(&mut para_lines, &mut blocks);
            flush_quote(&mut quote_lines, &mut blocks);
            let children = parse_markdown_inlines(li_rest.trim());
            list_items.push(DomNode::ListItem(children));
            continue;
        }

        flush_list(&mut list_items, &mut blocks);
        flush_quote(&mut quote_lines, &mut blocks);
        para_lines.push(trimmed);
    }

    if in_fence && !fence_buf.is_empty() {
        blocks.push(DomNode::CodeBlock(String::from(fence_buf.trim_end())));
    }
    flush_para(&mut para_lines, &mut blocks);
    flush_list(&mut list_items, &mut blocks);
    flush_quote(&mut quote_lines, &mut blocks);

    if title.is_empty() {
        title = String::from(fallback_title);
    }

    ParsedDocument {
        title,
        root: DomNode::Document(blocks),
    }
}

fn collect_plain_text(nodes: &[DomNode]) -> String {
    let mut out = String::new();
    for n in nodes {
        match n {
            DomNode::Text(s) | DomNode::InlineCode(s) | DomNode::CodeBlock(s) => out.push_str(s),
            DomNode::Link { children, .. }
            | DomNode::Heading { children, .. }
            | DomNode::Paragraph(children)
            | DomNode::ListItem(children)
            | DomNode::Blockquote(children) => out.push_str(&collect_plain_text(children)),
            DomNode::Document(v) | DomNode::UnorderedList(v) => {
                out.push_str(&collect_plain_text(v));
            }
        }
    }
    String::from(out.trim())
}

fn write_inlines_markdown(nodes: &[DomNode], base: &str, out: &mut String) {
    for n in nodes {
        match n {
            DomNode::Text(s) => out.push_str(s),
            DomNode::InlineCode(s) => {
                out.push('`');
                out.push_str(s);
                out.push('`');
            }
            DomNode::Link { href, children } => {
                let label = collect_plain_text(children);
                let resolved = resolve_href(base, href).unwrap_or_else(|| href.clone());
                let _ = write!(
                    out,
                    "[{}]({})",
                    if label.is_empty() { &resolved } else { &label },
                    resolved
                );
            }
            _ => {}
        }
    }
}

/// Serializes a [`ParsedDocument`] [`DomNode`] AST into clean, distraction-free Markdown
/// suitable for saving under `/bookmarks/` on the FAT32 SD card (`s` shortcut).
pub fn render_dom_to_markdown(doc: &ParsedDocument, source_url: &str) -> String {
    let mut md = String::with_capacity(1024);
    let _ = writeln!(md, "# {}", doc.title);
    let _ = writeln!(md);
    let _ = writeln!(md, "> Saved by KlastBrowser from `{source_url}`");
    let _ = writeln!(md);

    let DomNode::Document(blocks) = &doc.root else {
        return md;
    };

    for blk in blocks {
        match blk {
            DomNode::Heading { level, children } => {
                let hashes = match level {
                    1 => "#",
                    2 => "##",
                    _ => "###",
                };
                let mut line = String::new();
                write_inlines_markdown(children, source_url, &mut line);
                let trimmed = line.trim();
                // Avoid duplicating the top `# title` if identical
                if *level == 1 && trimmed == doc.title {
                    continue;
                }
                let _ = writeln!(md, "{hashes} {trimmed}\n");
            }
            DomNode::Paragraph(children) => {
                let mut line = String::new();
                write_inlines_markdown(children, source_url, &mut line);
                let trimmed = line.trim();
                if !trimmed.is_empty() {
                    let _ = writeln!(md, "{trimmed}\n");
                }
            }
            DomNode::UnorderedList(items) => {
                for item in items {
                    if let DomNode::ListItem(children) = item {
                        let mut line = String::new();
                        write_inlines_markdown(children, source_url, &mut line);
                        let _ = writeln!(md, "- {}", line.trim());
                    }
                }
                let _ = writeln!(md);
            }
            DomNode::Blockquote(children) => {
                let mut line = String::new();
                write_inlines_markdown(children, source_url, &mut line);
                let _ = writeln!(md, "> {}\n", line.trim());
            }
            DomNode::CodeBlock(code) => {
                let _ = writeln!(md, "```\n{code}\n```\n");
            }
            _ => {}
        }
    }
    md
}

// =============================================================================
// Multi-Span `DrawList` Layout Engine & `KlastBrowserActor`
// =============================================================================

#[derive(Debug, Clone)]
struct StyledSpan {
    col: u32,
    text: String,
    fg: u32,
    bg: Option<u32>,
}

#[derive(Debug, Clone, Default)]
struct VisualLine {
    row_bg: Option<u32>,
    quote_bar: bool,
    code_box: bool,
    spans: Vec<StyledSpan>,
}

#[derive(Debug, Clone)]
struct IndexedLink {
    index: usize,
    label: String,
    target: String,
}

struct LineBuilder {
    max_cols: u32,
    indent_cols: u32,
    cur_col: u32,
    row_bg: Option<u32>,
    quote_bar: bool,
    spans: Vec<StyledSpan>,
    out_lines: Vec<VisualLine>,
}

impl LineBuilder {
    fn new(max_cols: u32, indent_cols: u32, row_bg: Option<u32>, quote_bar: bool) -> Self {
        Self {
            max_cols: max_cols.max(16),
            indent_cols,
            cur_col: indent_cols,
            row_bg,
            quote_bar,
            spans: Vec::new(),
            out_lines: Vec::new(),
        }
    }

    fn newline(&mut self) {
        let spans = core::mem::take(&mut self.spans);
        self.out_lines.push(VisualLine {
            row_bg: self.row_bg,
            quote_bar: self.quote_bar,
            code_box: false,
            spans,
        });
        self.cur_col = self.indent_cols;
    }

    fn push_token(&mut self, token: &str, fg: u32, bg: Option<u32>) {
        if token.is_empty() {
            return;
        }
        let tok_len = token.chars().count() as u32;
        if self.cur_col > self.indent_cols && self.cur_col + tok_len > self.max_cols {
            if token.trim().is_empty() {
                self.newline();
                return;
            }
            self.newline();
        }

        // Split oversized tokens (e.g. long URLs) cleanly across multiple lines
        let mut rem = token;
        while !rem.is_empty() {
            let avail = self.max_cols.saturating_sub(self.cur_col).max(1) as usize;
            let rem_chars = rem.chars().count();
            if rem_chars <= avail {
                self.append_span(rem, fg, bg);
                break;
            }
            let split_byte = rem
                .char_indices()
                .nth(avail)
                .map(|(b, _)| b)
                .unwrap_or(rem.len());
            self.append_span(&rem[..split_byte], fg, bg);
            rem = &rem[split_byte..];
            if !rem.is_empty() {
                self.newline();
            }
        }
    }

    fn append_span(&mut self, s: &str, fg: u32, bg: Option<u32>) {
        let chars_cnt = s.chars().count() as u32;
        if let Some(last) = self.spans.last_mut()
            && last.fg == fg
            && last.bg == bg
            && last.col + (last.text.chars().count() as u32) == self.cur_col
        {
            last.text.push_str(s);
        } else {
            self.spans.push(StyledSpan {
                col: self.cur_col,
                text: String::from(s),
                fg,
                bg,
            });
        }
        self.cur_col += chars_cnt;
    }

    fn push_wrapped_text(&mut self, text: &str, fg: u32, bg: Option<u32>) {
        let mut is_space: Option<bool> = None;
        let mut run = String::new();
        for ch in text.chars() {
            let sp = ch == ' ';
            if is_space == Some(sp) {
                run.push(ch);
            } else {
                if !run.is_empty() {
                    self.push_token(&run, fg, bg);
                    run.clear();
                }
                is_space = Some(sp);
                run.push(ch);
            }
        }
        if !run.is_empty() {
            self.push_token(&run, fg, bg);
        }
    }

    fn finish(mut self) -> Vec<VisualLine> {
        if !self.spans.is_empty() {
            self.newline();
        }
        self.out_lines
    }
}

fn layout_inlines(
    nodes: &[DomNode],
    base_url: &str,
    default_fg: u32,
    builder: &mut LineBuilder,
    links: &mut Vec<IndexedLink>,
) {
    for node in nodes {
        match node {
            DomNode::Text(s) => {
                builder.push_wrapped_text(s, default_fg, None);
            }
            DomNode::InlineCode(code) => {
                let padded = format!(" {code} ");
                builder.push_token(&padded, BR_CODE_FG, Some(BR_INLINE_CODE_BG));
            }
            DomNode::Link { href, children } => {
                let label = collect_plain_text(children);
                let display = if label.is_empty() {
                    href.as_str()
                } else {
                    label.as_str()
                };
                if let Some(target) = resolve_href(base_url, href) {
                    let idx = links.len() + 1;
                    links.push(IndexedLink {
                        index: idx,
                        label: String::from(display),
                        target,
                    });
                    builder.push_wrapped_text(display, BR_LINK_FG, None);
                    let badge = format!("[{idx}]");
                    builder.push_token(&badge, BR_LINK_IDX_FG, Some(BR_LINK_IDX_BG));
                } else {
                    builder.push_wrapped_text(display, BR_LINK_FG, None);
                }
            }
            _ => {}
        }
    }
}

fn layout_document(
    doc: &ParsedDocument,
    base_url: &str,
    max_cols: u32,
) -> (Vec<VisualLine>, Vec<IndexedLink>) {
    let cols = max_cols.max(20);
    let mut lines: Vec<VisualLine> = Vec::new();
    let mut links: Vec<IndexedLink> = Vec::new();

    let push_blank = |lines: &mut Vec<VisualLine>| {
        if lines.last().is_some_and(|l| !l.spans.is_empty() || l.code_box) {
            lines.push(VisualLine::default());
        }
    };

    let DomNode::Document(blocks) = &doc.root else {
        return (lines, links);
    };

    for blk in blocks {
        match blk {
            DomNode::Heading { level, children } => {
                push_blank(&mut lines);
                match level {
                    1 => {
                        let mut b = LineBuilder::new(cols, 1, Some(BR_H1_BG), false);
                        b.push_token("◆ ", BR_H1_FG, None);
                        layout_inlines(children, base_url, BR_H1_FG, &mut b, &mut links);
                        lines.extend(b.finish());
                        let rule: String = core::iter::repeat_n('═', cols as usize).collect();
                        lines.push(VisualLine {
                            row_bg: None,
                            quote_bar: false,
                            code_box: false,
                            spans: vec![StyledSpan {
                                col: 0,
                                text: rule,
                                fg: BR_ADDR_BORDER,
                                bg: None,
                            }],
                        });
                    }
                    2 => {
                        let mut b = LineBuilder::new(cols, 0, None, false);
                        b.push_token("── ", BR_H2_FG, None);
                        layout_inlines(children, base_url, BR_H2_FG, &mut b, &mut links);
                        lines.extend(b.finish());
                    }
                    _ => {
                        let mut b = LineBuilder::new(cols, 0, None, false);
                        b.push_token("▸ ", BR_H3_FG, None);
                        layout_inlines(children, base_url, BR_H3_FG, &mut b, &mut links);
                        lines.extend(b.finish());
                    }
                }
                push_blank(&mut lines);
            }

            DomNode::Paragraph(children) => {
                let mut b = LineBuilder::new(cols, 0, None, false);
                layout_inlines(children, base_url, BR_TEXT_FG, &mut b, &mut links);
                lines.extend(b.finish());
                push_blank(&mut lines);
            }

            DomNode::UnorderedList(items) => {
                for item in items {
                    if let DomNode::ListItem(children) = item {
                        let mut b = LineBuilder::new(cols, 4, None, false);
                        b.spans.push(StyledSpan {
                            col: 2,
                            text: String::from("• "),
                            fg: BR_H1_FG,
                            bg: None,
                        });
                        layout_inlines(children, base_url, BR_TEXT_FG, &mut b, &mut links);
                        lines.extend(b.finish());
                    }
                }
                push_blank(&mut lines);
            }

            DomNode::Blockquote(children) => {
                let mut b = LineBuilder::new(cols, 2, Some(BR_QUOTE_BG), true);
                layout_inlines(children, base_url, BR_QUOTE_FG, &mut b, &mut links);
                lines.extend(b.finish());
                push_blank(&mut lines);
            }

            DomNode::CodeBlock(code) => {
                let max_code_cols = cols.saturating_sub(4).max(12) as usize;
                for raw_line in code.lines() {
                    let clipped: String = raw_line.chars().take(max_code_cols).collect();
                    lines.push(VisualLine {
                        row_bg: Some(BR_CODE_BG),
                        quote_bar: false,
                        code_box: true,
                        spans: vec![StyledSpan {
                            col: 2,
                            text: clipped,
                            fg: BR_CODE_FG,
                            bg: None,
                        }],
                    });
                }
                push_blank(&mut lines);
            }

            _ => {}
        }
    }

    // Append compact footer index of links when links exist
    if !links.is_empty() {
        push_blank(&mut lines);
        let rule: String = core::iter::repeat_n('─', cols as usize).collect();
        lines.push(VisualLine {
            row_bg: None,
            quote_bar: false,
            code_box: false,
            spans: vec![StyledSpan {
                col: 0,
                text: rule,
                fg: BR_STATUS_BORDER,
                bg: None,
            }],
        });
        lines.push(VisualLine {
            row_bg: None,
            quote_bar: false,
            code_box: false,
            spans: vec![StyledSpan {
                col: 0,
                text: String::from("Links Reference (press 'g <num>' + Enter to follow):"),
                fg: BR_MUTED_FG,
                bg: None,
            }],
        });
        for lnk in &links {
            let entry = format!("  [{}] {} -> {}", lnk.index, lnk.label, lnk.target);
            let clipped: String = entry.chars().take(cols as usize).collect();
            lines.push(VisualLine {
                row_bg: None,
                quote_bar: false,
                code_box: false,
                spans: vec![StyledSpan {
                    col: 0,
                    text: clipped,
                    fg: BR_MUTED_FG,
                    bg: None,
                }],
            });
        }
    }

    (lines, links)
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

/// Native `klast` web & Markdown browser actor rendering [`DomNode`] trees into `CompositorActor`.
pub struct KlastBrowserActor {
    current_target: String,
    used_tls13: bool,
    is_local_file: bool,
    history: Vec<String>,
    doc: ParsedDocument,
    visual_lines: Vec<VisualLine>,
    links: Vec<IndexedLink>,
    layout_cols: u32,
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
        } else {
            initial_target
        };
        let is_local = !rewritten.starts_with("http://") && !rewritten.starts_with("https://");
        let placeholder = ParsedDocument {
            title: String::from("Loading..."),
            root: DomNode::Document(vec![DomNode::Paragraph(vec![DomNode::Text(format!(
                "Fetching {rewritten} ..."
            ))])]),
        };

        Self {
            current_target: rewritten.clone(),
            used_tls13: rewritten.starts_with("https://"),
            is_local_file: is_local,
            history: Vec::new(),
            doc: placeholder,
            visual_lines: Vec::new(),
            links: Vec::new(),
            layout_cols: 0,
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

    fn content_cols(&self) -> u32 {
        (self.win_w.saturating_sub(20) / FONT_WIDTH).max(20)
    }

    fn visible_rows(&self) -> usize {
        let body_h = self.win_h.saturating_sub(ADDR_BAR_H + STATUS_BAR_H + 8);
        ((body_h / FONT_HEIGHT) as usize).max(1)
    }

    fn clamp_scroll(&mut self) {
        let vis = self.visible_rows();
        let max_scroll = self.visual_lines.len().saturating_sub(vis);
        if self.scroll_row > max_scroll {
            self.scroll_row = max_scroll;
        }
    }

    fn rebuild_layout(&mut self) {
        let cols = self.content_cols();
        self.layout_cols = cols;
        let (vlines, links) = layout_document(&self.doc, &self.current_target, cols);
        self.visual_lines = vlines;
        self.links = links;
        self.clamp_scroll();
        self.gui_dirty = true;
    }

    fn navigate_to(&mut self, raw_target: String, push_history: bool, ctx: &mut Context<'_>) {
        let target =
            if raw_target.starts_with("http://") || raw_target.starts_with("https://") {
                rewrite_url(&raw_target)
            } else if raw_target.starts_with('/') {
                normalize_slash_path(&raw_target)
            } else {
                resolve_href(&self.current_target, &raw_target)
                    .unwrap_or_else(|| format!("/{raw_target}"))
            };

        if push_history && !self.current_target.is_empty() && self.current_target != target {
            self.history.push(self.current_target.clone());
        }

        self.current_target = target.clone();
        self.scroll_row = 0;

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

        let mut slug = String::new();
        for ch in self.doc.title.chars() {
            if slug.len() >= 24 {
                break;
            }
            if ch.is_ascii_alphanumeric() {
                slug.push(ch.to_ascii_lowercase());
            } else if (ch == ' ' || ch == '-' || ch == '_') && !slug.ends_with('_') && !slug.is_empty()
            {
                slug.push('_');
            }
        }
        let slug = slug.trim_matches('_');
        let filename = if slug.is_empty() {
            String::from("page.md")
        } else {
            format!("{slug}.md")
        };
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
        is_html_hint: bool,
        raw_bytes: &[u8],
        ctx: &mut Context<'_>,
    ) {
        let text = core::str::from_utf8(raw_bytes).unwrap_or("");
        let is_explicit_markdown = source.ends_with(".md") || source.ends_with(".txt");
        let looks_html = !is_explicit_markdown
            && (is_html_hint
                || source.ends_with(".html")
                || source.ends_with(".htm")
                || text.contains("<html")
                || text.contains("<HTML")
                || text.contains("<!DOCTYPE")
                || text.contains("<body")
                || text.contains("<h1"));

        let fallback_title = source.rsplit('/').find(|s| !s.is_empty()).unwrap_or(source);
        self.doc = if looks_html {
            parse_html_to_dom(text, fallback_title)
        } else {
            parse_markdown_to_dom(text, fallback_title)
        };
        self.scroll_row = 0;
        self.rebuild_layout();
        self.sync_window_title(ctx);
        self.status_msg = format!(
            "{} links │ j/k: scroll │ g <n>: follow │ b: back │ s: save .md │ q: quit",
            self.links.len()
        );
        ctx.emit_console(format!(
            "[KlastBrowser] rendered '{}' — title=\"{}\" ({} links, {} lines)\n",
            self.current_target,
            self.doc.title,
            self.links.len(),
            self.visual_lines.len()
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
                        self.gui_dirty = true;
                    }
                    b'B' => {
                        self.scroll_row = self.scroll_row.saturating_add(2);
                        self.clamp_scroll();
                        self.gui_dirty = true;
                    }
                    b'H' => {
                        self.scroll_row = 0;
                        self.gui_dirty = true;
                    }
                    b'F' => {
                        self.scroll_row = usize::MAX;
                        self.clamp_scroll();
                        self.gui_dirty = true;
                    }
                    b'~' => {
                        if param == 5 {
                            self.scroll_row = self.scroll_row.saturating_sub(page);
                            self.gui_dirty = true;
                        } else if param == 6 {
                            self.scroll_row = self.scroll_row.saturating_add(page);
                            self.clamp_scroll();
                            self.gui_dirty = true;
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
                self.clamp_scroll();
                self.gui_dirty = true;
            }
            b'k' => {
                self.scroll_row = self.scroll_row.saturating_sub(2);
                self.gui_dirty = true;
            }
            b' ' | b'd' | 0x06 => {
                self.scroll_row = self.scroll_row.saturating_add(page);
                self.clamp_scroll();
                self.gui_dirty = true;
            }
            b'u' | 0x02 => {
                self.scroll_row = self.scroll_row.saturating_sub(page);
                self.gui_dirty = true;
            }
            b'G' => {
                self.scroll_row = usize::MAX;
                self.clamp_scroll();
                self.gui_dirty = true;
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
                            // Support `gg` -> top of page!
                            self.scroll_row = 0;
                            return;
                        }
                        match arg.parse::<usize>() {
                            Ok(num) if num >= 1 && num <= self.links.len() => {
                                let target = self.links[num - 1].target.clone();
                                self.navigate_to(target, true, ctx);
                            }
                            _ => {
                                self.status_msg = format!(
                                    "Invalid link #[{arg}] (page has {} links)",
                                    self.links.len()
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
                // In `g <num>`, skip leading space after `g` and support immediate `gg` top jump
                if self.prompt_mode == PromptMode::GotoLink
                    && self.prompt_buf.is_empty()
                    && byte == b'g'
                {
                    self.prompt_mode = PromptMode::None;
                    self.scroll_row = 0;
                    self.gui_dirty = true;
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
        if self.layout_cols != self.content_cols() {
            self.rebuild_layout();
        }

        let w = self.win_w;
        let h = self.win_h;
        let mut dl = DrawList::with_capacity(96);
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

        // 2. Document Viewport (`DomNode` visual lines)
        let body_y = ADDR_BAR_H + 4;
        let vis_rows = self.visible_rows();
        let pad_x = 10u32;

        for row_idx in 0..vis_rows {
            let line_idx = self.scroll_row + row_idx;
            let Some(vline) = self.visual_lines.get(line_idx) else {
                break;
            };
            let ry = body_y + (row_idx as u32) * FONT_HEIGHT;

            if let Some(bg) = vline.row_bg {
                let box_x = pad_x.saturating_sub(4);
                let box_w = w.saturating_sub(box_x * 2);
                dl.fill_rect(Rect::new(box_x, ry, box_w, FONT_HEIGHT), bg);
                if vline.code_box {
                    dl.fill_rect(Rect::new(box_x, ry, 2, FONT_HEIGHT), BR_CODE_BORDER);
                }
            }
            if vline.quote_bar {
                dl.fill_rect(Rect::new(pad_x, ry, 3, FONT_HEIGHT), BR_QUOTE_BAR);
            }

            for span in &vline.spans {
                if !span.text.is_empty() {
                    let sx = pad_x + span.col * FONT_WIDTH;
                    dl.draw_text(sx, ry, span.text.clone(), span.fg, span.bg);
                }
            }
        }

        // 3. Bottom Navigation / Link Prompt Status Bar
        let status_y = h.saturating_sub(STATUS_BAR_H);
        dl.fill_rect(Rect::new(0, status_y, w, STATUS_BAR_H), BR_STATUS_BG);
        dl.fill_rect(Rect::new(0, status_y, w, 1), BR_STATUS_BORDER);

        let total_lines = self.visual_lines.len().max(1);
        let pct = (((self.scroll_row + vis_rows).min(total_lines)) * 100) / total_lines;
        let pct_str = format!("{pct:>3}%");
        let pct_w = (pct_str.len() as u32) * FONT_WIDTH;
        let pct_x = w.saturating_sub(pct_w + 8);
        dl.draw_text(pct_x, status_y + 3, pct_str, BR_H1_FG, None);

        let avail_cols = (pct_x.saturating_sub(14) / FONT_WIDTH) as usize;
        match self.prompt_mode {
            PromptMode::GotoLink => {
                let p = format!(" FOLLOW LINK # (1..{}): {}█", self.links.len(), self.prompt_buf);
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
                let clipped: String = self.status_msg.chars().take(avail_cols).collect();
                let fg = if self.status_msg.starts_with("error:")
                    || self.status_msg.starts_with("Invalid")
                {
                    BR_WARN_FG
                } else {
                    BR_MUTED_FG
                };
                dl.draw_text(8, status_y + 3, clipped, fg, None);
            }
        }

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
                            let is_html = resp.headers.iter().any(|(k, v)| {
                                k.eq_ignore_ascii_case("content-type")
                                    && v.to_ascii_lowercase().contains("html")
                            });
                            self.apply_loaded_payload(&url, is_html, &resp.body, ctx);
                        }
                        Err(err) => {
                            self.doc = ParsedDocument {
                                title: String::from("Network Error"),
                                root: DomNode::Document(vec![
                                    DomNode::Heading {
                                        level: 1,
                                        children: vec![DomNode::Text(String::from(
                                            "Failed to Load Remote Page",
                                        ))],
                                    },
                                    DomNode::Paragraph(vec![DomNode::Text(format!(
                                        "Target: {url}"
                                    ))]),
                                    DomNode::Blockquote(vec![DomNode::Text(err.clone())]),
                                ]),
                            };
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
                        self.apply_loaded_payload(&target, false, &data, ctx);
                    }
                    (PendingStorageOp::LoadPage { target }, StorageEvent::Error { message }) => {
                        self.doc = ParsedDocument {
                            title: String::from("File Not Found"),
                            root: DomNode::Document(vec![
                                DomNode::Heading {
                                    level: 1,
                                    children: vec![DomNode::Text(String::from(
                                        "Local FAT32 File Error",
                                    ))],
                                },
                                DomNode::Paragraph(vec![DomNode::Text(format!(
                                    "Could not read '{target}': {message}"
                                ))]),
                            ]),
                        };
                        self.rebuild_layout();
                        self.status_msg = format!("error: {message}");
                        ctx.emit_console(format!("[KlastBrowser] error: {message}\n"));
                    }
                    (
                        PendingStorageOp::EnsureBookmarksDir { slug_path, payload },
                        StorageEvent::Ok { .. } | StorageEvent::Error { .. },
                    ) => {
                        // Whether `/bookmarks` was newly created or already existed, write the Markdown file now.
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
