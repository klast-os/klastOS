// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Zero-dependency UTF-8 lexer and interactive REPL block-completeness analyzer for KlastScript.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::value::{ScriptError, Span};

/// Lexical token kind emitted by [`tokenize`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    // Literals & Identifiers
    /// 64-bit integer literal (`42` or `0x38BDF8`).
    Int(i64),
    /// String literal (`"hello"`).
    Str(String),
    /// Variable or function identifier.
    Ident(String),

    // Keywords
    /// `let`
    Let,
    /// `func`
    Func,
    /// `return`
    Return,
    /// `if`
    If,
    /// `then`
    Then,
    /// `else`
    Else,
    /// `elseif`
    ElseIf,
    /// `while`
    While,
    /// `do`
    Do,
    /// `for`
    For,
    /// `in`
    In,
    /// `end`
    End,
    /// `and`
    And,
    /// `or`
    Or,
    /// `not`
    Not,
    /// `break`
    Break,
    /// `continue`
    Continue,
    /// `true`
    True,
    /// `false`
    False,
    /// `null`
    Null,

    // Operators & Delimiters
    /// `+`
    Plus,
    /// `-`
    Minus,
    /// `*`
    Star,
    /// `/`
    Slash,
    /// `%`
    Percent,
    /// `=`
    Assign,
    /// `==`
    EqEq,
    /// `!=` (also `~=` / `<>`)
    NotEq,
    /// `<`
    Lt,
    /// `<=`
    LtEq,
    /// `>`
    Gt,
    /// `>=`
    GtEq,
    /// `..` (exclusive range `0..10`)
    DotDot,
    /// `..=` (inclusive range `0..=10`)
    DotDotEq,
    /// `(`
    LParen,
    /// `)`
    RParen,
    /// `[`
    LBracket,
    /// `]`
    RBracket,
    /// `,`
    Comma,
    /// `;`
    Semicolon,
    /// End of source input.
    Eof,
}

/// Source-annotated lexical token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    /// Token category and payload.
    pub kind: TokenKind,
    /// 1-based line and column where this token begins.
    pub span: Span,
}

/// Result of checking whether a multi-line interactive `repl` buffer is ready to evaluate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReplLineStatus {
    /// All `func`/`if`/`while`/`for`..`end` blocks and brackets are balanced.
    Complete,
    /// Waiting for closing `end`, `)`, or `]` on subsequent lines (`..> ` prompt).
    Incomplete,
    /// Immediate lexical error (e.g., unterminated string literal on a single line).
    Error(ScriptError),
}

/// Scans `source` into a sequence of [`Token`]s ending with [`TokenKind::Eof`].
pub fn tokenize(source: &str) -> Result<Vec<Token>, ScriptError> {
    let chars: Vec<char> = source.chars().collect();
    let len = chars.len();
    let mut idx = 0usize;
    let mut line = 1u32;
    let mut col = 1u32;
    let mut tokens = Vec::new();

    while idx < len {
        let ch = chars[idx];

        // Newlines & whitespace
        if ch == '\n' {
            idx += 1;
            line += 1;
            col = 1;
            continue;
        }
        if ch.is_whitespace() {
            idx += 1;
            col += 1;
            continue;
        }

        // `--` single-line comment
        if ch == '-' && idx + 1 < len && chars[idx + 1] == '-' {
            while idx < len && chars[idx] != '\n' {
                idx += 1;
                col += 1;
            }
            continue;
        }

        let span = Span::new(line, col);

        // String literals (`"..."` or `'...'`)
        if ch == '"' || ch == '\'' {
            let quote = ch;
            idx += 1;
            col += 1;
            let mut buf = String::new();
            let mut closed = false;
            while idx < len {
                let c = chars[idx];
                if c == '\n' {
                    return Err(ScriptError::syntax(
                        span,
                        "unterminated string literal before end of line",
                    ));
                }
                idx += 1;
                col += 1;
                if c == quote {
                    closed = true;
                    break;
                }
                if c == '\\' {
                    if idx >= len {
                        return Err(ScriptError::syntax(span, "unterminated escape in string"));
                    }
                    let esc = chars[idx];
                    idx += 1;
                    col += 1;
                    match esc {
                        'n' => buf.push('\n'),
                        'r' => buf.push('\r'),
                        't' => buf.push('\t'),
                        '\\' => buf.push('\\'),
                        '"' => buf.push('"'),
                        '\'' => buf.push('\''),
                        other => {
                            return Err(ScriptError::syntax(
                                Span::new(line, col.saturating_sub(1)),
                                format!("unknown string escape '\\{other}'"),
                            ));
                        }
                    }
                } else {
                    buf.push(c);
                }
            }
            if !closed {
                return Err(ScriptError::syntax(span, "unterminated string literal"));
            }
            tokens.push(Token {
                kind: TokenKind::Str(buf),
                span,
            });
            continue;
        }

        // Integer literals (decimal `42` or hexadecimal `0x38BDF8`)
        if ch.is_ascii_digit() {
            if ch == '0' && idx + 1 < len && (chars[idx + 1] == 'x' || chars[idx + 1] == 'X') {
                idx += 2;
                col += 2;
                let mut hex_str = String::new();
                while idx < len && (chars[idx].is_ascii_hexdigit() || chars[idx] == '_') {
                    if chars[idx] != '_' {
                        hex_str.push(chars[idx]);
                    }
                    idx += 1;
                    col += 1;
                }
                if hex_str.is_empty() {
                    return Err(ScriptError::syntax(
                        span,
                        "expected hexadecimal digits after '0x'",
                    ));
                }
                let val = i64::from_str_radix(&hex_str, 16).map_err(|_| {
                    ScriptError::syntax(span, format!("hexadecimal literal '0x{hex_str}' overflows Int"))
                })?;
                tokens.push(Token {
                    kind: TokenKind::Int(val),
                    span,
                });
            } else {
                let mut num_str = String::new();
                while idx < len && (chars[idx].is_ascii_digit() || chars[idx] == '_') {
                    if chars[idx] != '_' {
                        num_str.push(chars[idx]);
                    }
                    idx += 1;
                    col += 1;
                }
                let val = num_str.parse::<i64>().map_err(|_| {
                    ScriptError::syntax(span, format!("integer literal '{num_str}' overflows Int"))
                })?;
                tokens.push(Token {
                    kind: TokenKind::Int(val),
                    span,
                });
            }
            continue;
        }

        // Identifiers & keywords
        if ch.is_ascii_alphabetic() || ch == '_' {
            let mut ident = String::new();
            while idx < len && (chars[idx].is_ascii_alphanumeric() || chars[idx] == '_') {
                ident.push(chars[idx]);
                idx += 1;
                col += 1;
            }
            let kind = match ident.as_str() {
                "let" => TokenKind::Let,
                "func" | "function" => TokenKind::Func,
                "return" => TokenKind::Return,
                "if" => TokenKind::If,
                "then" => TokenKind::Then,
                "else" => TokenKind::Else,
                "elseif" | "elif" => TokenKind::ElseIf,
                "while" => TokenKind::While,
                "do" => TokenKind::Do,
                "for" => TokenKind::For,
                "in" => TokenKind::In,
                "end" => TokenKind::End,
                "and" => TokenKind::And,
                "or" => TokenKind::Or,
                "not" => TokenKind::Not,
                "break" => TokenKind::Break,
                "continue" => TokenKind::Continue,
                "true" => TokenKind::True,
                "false" => TokenKind::False,
                "null" | "nil" => TokenKind::Null,
                _ => TokenKind::Ident(ident),
            };
            tokens.push(Token { kind, span });
            continue;
        }

        // Multi-character operators
        let next = if idx + 1 < len { Some(chars[idx + 1]) } else { None };
        let next2 = if idx + 2 < len { Some(chars[idx + 2]) } else { None };

        if ch == '.' && next == Some('.') {
            if next2 == Some('=') {
                idx += 3;
                col += 3;
                tokens.push(Token {
                    kind: TokenKind::DotDotEq,
                    span,
                });
            } else {
                idx += 2;
                col += 2;
                tokens.push(Token {
                    kind: TokenKind::DotDot,
                    span,
                });
            }
            continue;
        }

        let two_char = match (ch, next) {
            ('=', Some('=')) => Some(TokenKind::EqEq),
            ('!', Some('=')) | ('~', Some('=')) | ('<', Some('>')) => Some(TokenKind::NotEq),
            ('<', Some('=')) => Some(TokenKind::LtEq),
            ('>', Some('=')) => Some(TokenKind::GtEq),
            _ => None,
        };
        if let Some(kind) = two_char {
            idx += 2;
            col += 2;
            tokens.push(Token { kind, span });
            continue;
        }

        let one_char = match ch {
            '+' => Some(TokenKind::Plus),
            '-' => Some(TokenKind::Minus),
            '*' => Some(TokenKind::Star),
            '/' => Some(TokenKind::Slash),
            '%' => Some(TokenKind::Percent),
            '=' => Some(TokenKind::Assign),
            '<' => Some(TokenKind::Lt),
            '>' => Some(TokenKind::Gt),
            '(' => Some(TokenKind::LParen),
            ')' => Some(TokenKind::RParen),
            '[' => Some(TokenKind::LBracket),
            ']' => Some(TokenKind::RBracket),
            ',' => Some(TokenKind::Comma),
            ';' => Some(TokenKind::Semicolon),
            _ => None,
        };
        if let Some(kind) = one_char {
            idx += 1;
            col += 1;
            tokens.push(Token { kind, span });
            continue;
        }

        return Err(ScriptError::syntax(
            span,
            format!("unexpected character '{ch}'"),
        ));
    }

    tokens.push(Token {
        kind: TokenKind::Eof,
        span: Span::new(line, col),
    });
    Ok(tokens)
}

/// Checks whether an interactive REPL buffer has balanced `func`/`if`/`while`/`for`..`end`
/// blocks and `(...)` / `[...]` delimiters.
pub fn check_repl_completeness(source: &str) -> ReplLineStatus {
    let tokens = match tokenize(source) {
        Ok(t) => t,
        Err(err) => return ReplLineStatus::Error(err),
    };

    let mut block_depth = 0i32;
    let mut paren_depth = 0i32;
    let mut bracket_depth = 0i32;
    let mut prev_was_else = false;

    for tok in &tokens {
        match tok.kind {
            TokenKind::If => {
                // `else if` does not open a second `end` block (handled like `elseif`)
                if !prev_was_else {
                    block_depth += 1;
                }
                prev_was_else = false;
            }
            TokenKind::Func | TokenKind::While | TokenKind::For => {
                block_depth += 1;
                prev_was_else = false;
            }
            TokenKind::Else => {
                prev_was_else = true;
            }
            TokenKind::End => {
                block_depth -= 1;
                prev_was_else = false;
            }
            TokenKind::LParen => {
                paren_depth += 1;
                prev_was_else = false;
            }
            TokenKind::RParen => {
                paren_depth -= 1;
                prev_was_else = false;
            }
            TokenKind::LBracket => {
                bracket_depth += 1;
                prev_was_else = false;
            }
            TokenKind::RBracket => {
                bracket_depth -= 1;
                prev_was_else = false;
            }
            TokenKind::Eof => {}
            _ => {
                prev_was_else = false;
            }
        }
    }

    if block_depth > 0 || paren_depth > 0 || bracket_depth > 0 {
        ReplLineStatus::Incomplete
    } else {
        ReplLineStatus::Complete
    }
}
