// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Asynchronous message-passing [`HttpClient`] trait, URL/HTTP/1.1 parsers, and HTML-to-text
//! stripper preparing the networking boundary for `ShellActor` and upcoming `KlastBrowserActor`.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use klastos_kernel::{Context, HttpRequest, HttpResponse, Message, SendError};

/// Canonical directory name registered by [`crate::net::NetActor`].
pub const NET_ACTOR_NAME: &str = "net";

/// Client-side error returned when dispatching an asynchronous HTTP request to `NetActor`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HttpClientError {
    /// `NetActor` (`"net"`) is not registered in the actor directory.
    NetActorUnavailable,
    /// `NetActor`'s message inbox could not accept the request.
    SendFailed(SendError),
}

impl fmt::Display for HttpClientError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NetActorUnavailable => f.write_str("NetActor ('net') is not registered"),
            Self::SendFailed(e) => write!(f, "failed to enqueue request to NetActor: {e}"),
        }
    }
}

/// Asynchronous message-passing HTTP/HTTPS client interface for KlastOS actors
/// (such as `ShellActor` and upcoming `KlastBrowserActor`).
pub trait HttpClient {
    /// Dispatches an asynchronous [`HttpRequest`] to `NetActor` via [`Message::HttpFetchRequest`],
    /// returning a unique correlation `request_id` matched by [`Message::HttpFetchResponse`].
    fn fetch_async(
        &mut self,
        request: HttpRequest,
        ctx: &mut Context<'_>,
    ) -> Result<u64, HttpClientError>;

    /// Convenience helper queuing an asynchronous `HTTP/1.1 GET` (plain TCP or TLS 1.3) for `url`.
    fn get_async(
        &mut self,
        url: impl Into<String>,
        ctx: &mut Context<'_>,
    ) -> Result<u64, HttpClientError> {
        self.fetch_async(HttpRequest::get(url), ctx)
    }
}

/// Reusable zero-shared-state [`HttpClient`] handle embeddable inside any KlastOS [`klastos_kernel::Actor`].
#[derive(Debug, Default, Clone)]
pub struct ActorHttpClient {
    next_request_id: u64,
}

impl ActorHttpClient {
    /// Creates a new [`ActorHttpClient`] with request correlation IDs starting at `1`.
    pub const fn new() -> Self {
        Self { next_request_id: 0 }
    }
}

impl HttpClient for ActorHttpClient {
    fn fetch_async(
        &mut self,
        request: HttpRequest,
        ctx: &mut Context<'_>,
    ) -> Result<u64, HttpClientError> {
        let Some(net_id) = ctx.lookup_actor(NET_ACTOR_NAME) else {
            return Err(HttpClientError::NetActorUnavailable);
        };
        self.next_request_id = self.next_request_id.wrapping_add(1);
        let req_id = self.next_request_id;
        ctx.send(
            net_id,
            Message::HttpFetchRequest {
                reply_to: ctx.self_id(),
                request_id: req_id,
                request,
            },
        )
        .map_err(HttpClientError::SendFailed)?;
        Ok(req_id)
    }
}

/// Decomposed `http://` or `https://` URL components.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedUrl {
    /// `true` for `https://` (TLS 1.3), `false` for `http://` (plain TCP).
    pub https: bool,
    /// Hostname or IPv4 literal (without port).
    pub host: String,
    /// Destination TCP port (`80` default for HTTP, `443` default for HTTPS).
    pub port: u16,
    /// Request path + optional query string (always starting with `'/'`).
    pub path: String,
}

impl ParsedUrl {
    /// Parses an `http://` or `https://` URL string.
    pub fn parse(raw: &str) -> Result<Self, String> {
        let trimmed = raw.trim();
        let (https, rest) = if let Some(r) = trimmed.strip_prefix("https://") {
            (true, r)
        } else if let Some(r) = trimmed.strip_prefix("http://") {
            (false, r)
        } else {
            return Err(String::from(
                "invalid URL scheme (expected 'http://' or 'https://')",
            ));
        };

        let default_port = if https { 443 } else { 80 };
        let (authority, path_part) = match rest.find('/') {
            Some(slash_idx) => (&rest[..slash_idx], &rest[slash_idx..]),
            None => (rest, "/"),
        };

        if authority.is_empty() {
            return Err(String::from("URL is missing a hostname or IPv4 address"));
        }

        let (host_str, port) = if let Some((h, p_str)) = authority.rsplit_once(':') {
            let parsed_port = p_str
                .parse::<u16>()
                .map_err(|_| format!("invalid TCP port '{p_str}' in URL"))?;
            if parsed_port == 0 {
                return Err(String::from("TCP port cannot be 0"));
            }
            (h, parsed_port)
        } else {
            (authority, default_port)
        };

        if host_str.is_empty() {
            return Err(String::from("URL hostname cannot be empty"));
        }

        Ok(Self {
            https,
            host: String::from(host_str),
            port,
            path: String::from(path_part),
        })
    }
}

/// Parses a raw HTTP/1.x wire payload into status code, reason phrase, headers, and decoded body.
pub fn parse_http_response(
    url: String,
    remote_ipv4: [u8; 4],
    remote_port: u16,
    used_tls13: bool,
    raw: &[u8],
) -> Result<HttpResponse, String> {
    let Some(hdr_end) = raw.windows(4).position(|w| w == b"\r\n\r\n") else {
        return Err(String::from("malformed HTTP response (missing CRLF header terminator)"));
    };

    let hdr_text = core::str::from_utf8(&raw[..hdr_end])
        .map_err(|_| String::from("HTTP response headers contain invalid UTF-8"))?;
    let raw_body = &raw[hdr_end + 4..];

    let mut lines = hdr_text.split("\r\n");
    let Some(status_line) = lines.next() else {
        return Err(String::from("empty HTTP status line"));
    };

    // Format: `HTTP/1.1 200 OK`
    let mut parts = status_line.splitn(3, ' ');
    let proto = parts.next().unwrap_or("");
    if !proto.starts_with("HTTP/1.") {
        return Err(format!("unsupported HTTP protocol version '{proto}'"));
    }
    let code_str = parts.next().unwrap_or("");
    let status_code = code_str
        .parse::<u16>()
        .map_err(|_| format!("invalid HTTP status code '{code_str}'"))?;
    let reason = String::from(parts.next().unwrap_or("").trim());

    let mut headers = Vec::new();
    let mut is_chunked = false;
    let mut content_length: Option<usize> = None;

    for line in lines {
        if line.is_empty() {
            continue;
        }
        if let Some((k, v)) = line.split_once(':') {
            let key = String::from(k.trim());
            let val = String::from(v.trim());
            if key.eq_ignore_ascii_case("transfer-encoding")
                && val.to_ascii_lowercase().contains("chunked")
            {
                is_chunked = true;
            } else if key.eq_ignore_ascii_case("content-length")
                && let Ok(n) = val.parse::<usize>()
            {
                content_length = Some(n);
            }
            headers.push((key, val));
        }
    }

    let body = if is_chunked {
        decode_chunked_body(raw_body)
    } else if let Some(len) = content_length {
        raw_body[..raw_body.len().min(len)].to_vec()
    } else {
        raw_body.to_vec()
    };

    Ok(HttpResponse {
        url,
        remote_ipv4,
        remote_port,
        used_tls13,
        status_code,
        reason,
        headers,
        body,
    })
}

fn decode_chunked_body(src: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(src.len());
    let mut pos = 0usize;
    while pos < src.len() {
        let Some(rel_end) = src[pos..].windows(2).position(|w| w == b"\r\n") else {
            break;
        };
        let size_line = core::str::from_utf8(&src[pos..pos + rel_end]).unwrap_or("");
        let hex_part = size_line.split(';').next().unwrap_or("").trim();
        let Ok(chunk_len) = usize::from_str_radix(hex_part, 16) else {
            break;
        };
        pos += rel_end + 2;
        if chunk_len == 0 {
            break;
        }
        let take = chunk_len.min(src.len().saturating_sub(pos));
        out.extend_from_slice(&src[pos..pos + take]);
        pos += take;
        if pos + 2 <= src.len() && &src[pos..pos + 2] == b"\r\n" {
            pos += 2;
        }
    }
    out
}

/// Converts an HTML (or plain-text) payload into clean terminal-friendly plain text,
/// omitting `<script>`/`<style>` blocks, preserving semantic block line breaks, and
/// decoding standard HTML character entities.
pub fn render_body_as_plain_text(headers: &[(String, String)], body: &[u8]) -> String {
    let text = match core::str::from_utf8(body) {
        Ok(s) => s,
        Err(_) => {
            let mut lossy = String::with_capacity(body.len());
            for &b in body {
                if (0x20..=0x7E).contains(&b) || b == b'\n' || b == b'\t' {
                    lossy.push(b as char);
                }
            }
            return lossy;
        }
    };

    let is_html = headers.iter().any(|(k, v)| {
        k.eq_ignore_ascii_case("content-type") && v.to_ascii_lowercase().contains("html")
    }) || text.contains("<html")
        || text.contains("<HTML")
        || text.contains("<!DOCTYPE")
        || text.contains("<body");

    if !is_html {
        return String::from(text.trim());
    }

    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    let mut skip_block: Option<&'static str> = None;
    let mut in_title = false;
    let mut title_buf = String::new();
    let mut last_was_space = true;
    let mut newline_streak = 2usize;

    while let Some(ch) = chars.next() {
        if ch == '<' {
            let mut tag = String::new();
            for tc in chars.by_ref() {
                if tc == '>' {
                    break;
                }
                if tag.len() < 96 {
                    tag.push(tc);
                }
            }
            let tag_lower = tag.trim().to_ascii_lowercase();
            let tag_name = tag_lower
                .split_whitespace()
                .next()
                .unwrap_or("")
                .trim_end_matches('/');

            if let Some(end_tag) = skip_block {
                if tag_name == end_tag {
                    skip_block = None;
                }
                continue;
            }

            match tag_name {
                "script" => {
                    skip_block = Some("/script");
                }
                "style" => {
                    skip_block = Some("/style");
                }
                "title" => {
                    in_title = true;
                    title_buf.clear();
                }
                "/title" => {
                    in_title = false;
                    let t = title_buf.trim();
                    if !t.is_empty() {
                        out.push_str("[Title] ");
                        out.push_str(t);
                        out.push_str("\n\n");
                        newline_streak = 2;
                        last_was_space = true;
                    }
                }
                "br" | "tr" | "/tr" => {
                    if newline_streak < 1 {
                        out.push('\n');
                        newline_streak += 1;
                        last_was_space = true;
                    }
                }
                "li" => {
                    if newline_streak == 0 {
                        out.push('\n');
                    }
                    out.push_str("  * ");
                    newline_streak = 0;
                    last_was_space = true;
                }
                "p" | "/p" | "div" | "/div" | "h1" | "/h1" | "h2" | "/h2" | "h3" | "/h3"
                | "section" | "/section" | "article" | "/article" | "header" | "footer" => {
                    if !out.is_empty() && newline_streak < 2 {
                        while out.ends_with(' ') {
                            out.pop();
                        }
                        while newline_streak < 2 {
                            out.push('\n');
                            newline_streak += 1;
                        }
                        last_was_space = true;
                    }
                }
                _ => {}
            }
            continue;
        }

        if skip_block.is_some() {
            continue;
        }

        let decoded_str: Option<&str>;
        let mut single_char = ch;
        if ch == '&' {
            let mut ent = String::new();
            while let Some(&nc) = chars.peek() {
                if nc == ';' {
                    chars.next();
                    break;
                }
                if nc.is_whitespace() || ent.len() >= 12 {
                    break;
                }
                ent.push(nc);
                chars.next();
            }
            decoded_str = match ent.as_str() {
                "amp" => Some("&"),
                "lt" => Some("<"),
                "gt" => Some(">"),
                "quot" => Some("\""),
                "apos" | "#39" => Some("'"),
                "nbsp" => Some(" "),
                "mdash" => Some("—"),
                "ndash" => Some("–"),
                "copy" => Some("(c)"),
                _ => {
                    single_char = '&';
                    None
                }
            };
        } else {
            decoded_str = None;
        }

        let mut push_ch = |c: char| {
            if in_title {
                if c.is_whitespace() {
                    if !title_buf.ends_with(' ') && !title_buf.is_empty() {
                        title_buf.push(' ');
                    }
                } else {
                    title_buf.push(c);
                }
                return;
            }
            if c.is_whitespace() {
                if !last_was_space {
                    out.push(' ');
                    last_was_space = true;
                }
            } else {
                out.push(c);
                last_was_space = false;
                newline_streak = 0;
            }
        };

        if let Some(s) = decoded_str {
            for ec in s.chars() {
                push_ch(ec);
            }
        } else {
            push_ch(single_char);
        }
    }

    String::from(out.trim())
}
