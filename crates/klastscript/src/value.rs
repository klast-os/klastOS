// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Dynamic [`Value`] representation, source [`Span`] locations, and friendly diagnostics
//! for **KlastScript** (`.ks`).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::{self, Write as _};

/// 1-based line and column coordinate in a `.ks` source file or REPL snippet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Span {
    /// 1-based line number (`1..`).
    pub line: u32,
    /// 1-based UTF-8 character column (`1..`).
    pub col: u32,
}

impl Span {
    /// Constructs a [`Span`] at `(line, col)`.
    pub const fn new(line: u32, col: u32) -> Self {
        Self { line, col }
    }
}

/// High-level category of a KlastScript diagnostic error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScriptErrorKind {
    /// Unterminated string, invalid number literal, or unrecognized character.
    Syntax,
    /// Type mismatch, division by zero, out-of-bounds index, undefined identifier, or hardware error.
    Runtime,
}

impl fmt::Display for ScriptErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax => f.write_str("SyntaxError"),
            Self::Runtime => f.write_str("RuntimeError"),
        }
    }
}

/// Line-annotated diagnostic returned by the KlastScript lexer, parser, compiler, or VM.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptError {
    /// Source coordinate where the error occurred.
    pub span: Span,
    /// Error category (`SyntaxError` or `RuntimeError`).
    pub kind: ScriptErrorKind,
    /// Beginner-friendly explanation of what went wrong.
    pub message: String,
}

impl ScriptError {
    /// Creates a [`ScriptErrorKind::Syntax`] error at `span`.
    pub fn syntax(span: Span, message: impl Into<String>) -> Self {
        Self {
            span,
            kind: ScriptErrorKind::Syntax,
            message: message.into(),
        }
    }

    /// Creates a [`ScriptErrorKind::Runtime`] error at `span`.
    pub fn runtime(span: Span, message: impl Into<String>) -> Self {
        Self {
            span,
            kind: ScriptErrorKind::Runtime,
            message: message.into(),
        }
    }
}

impl fmt::Display for ScriptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.span.line > 0 {
            write!(
                f,
                "{} at line {}, col {}: {}",
                self.kind, self.span.line, self.span.col, self.message
            )
        } else {
            write!(f, "{}: {}", self.kind, self.message)
        }
    }
}

/// Runtime value manipulated by KlastScript programs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// Signed 64-bit integer (`42`, `-7`, `0x38BDF8`).
    Int(i64),
    /// Boolean truth value (`true` or `false`).
    Bool(bool),
    /// Heap-allocated UTF-8 string (`"Hello, KlastOS!"`).
    Str(String),
    /// Ordered dynamic list of values (`[1, 2, "three"]`).
    List(Vec<Value>),
    /// Absence of a value (`null`).
    Null,
}

impl Value {
    /// Human-readable KlastScript type name (`"Int"`, `"Bool"`, `"String"`, `"List"`, `"Null"`).
    pub const fn type_name(&self) -> &'static str {
        match self {
            Self::Int(_) => "Int",
            Self::Bool(_) => "Bool",
            Self::Str(_) => "String",
            Self::List(_) => "List",
            Self::Null => "Null",
        }
    }

    /// KlastScript truthiness rule (`false` and `null` are falsy; all other values are truthy).
    pub const fn is_truthy(&self) -> bool {
        !matches!(self, Self::Bool(false) | Self::Null)
    }

    /// Converts a value to its unquoted `print()` / `str()` string form.
    pub fn to_display_string(&self) -> String {
        match self {
            Self::Int(n) => format!("{n}"),
            Self::Bool(b) => String::from(if *b { "true" } else { "false" }),
            Self::Str(s) => s.clone(),
            Self::List(items) => {
                let mut out = String::from("[");
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    out.push_str(&item.to_repr_string());
                }
                out.push(']');
                out
            }
            Self::Null => String::from("null"),
        }
    }

    /// Converts a value to its quoted programmer representation (used for REPL `=>` echoes and lists).
    pub fn to_repr_string(&self) -> String {
        match self {
            Self::Str(s) => {
                let mut out = String::with_capacity(s.len() + 2);
                out.push('"');
                for ch in s.chars() {
                    match ch {
                        '\n' => out.push_str("\\n"),
                        '\r' => out.push_str("\\r"),
                        '\t' => out.push_str("\\t"),
                        '"' => out.push_str("\\\""),
                        '\\' => out.push_str("\\\\"),
                        other => out.push(other),
                    }
                }
                out.push('"');
                out
            }
            other => other.to_display_string(),
        }
    }

    /// Parses a 24-bit RGB color (`0x00RRGGBB`) from either `Value::Int(0x38BDF8)` or
    /// `Value::Str("#38BDF8" | "0x38BDF8")`.
    pub fn as_rgb_color(&self, span: Span) -> Result<u32, ScriptError> {
        match self {
            Self::Int(v) => {
                if *v < 0 || *v > 0x00FF_FFFF {
                    return Err(ScriptError::runtime(
                        span,
                        format!("hex color {v:#x} out of 24-bit RGB range (0x000000..0xFFFFFF)"),
                    ));
                }
                Ok(*v as u32)
            }
            Self::Str(s) => {
                let trimmed = s.trim();
                let hex_digits = trimmed
                    .strip_prefix('#')
                    .or_else(|| trimmed.strip_prefix("0x"))
                    .or_else(|| trimmed.strip_prefix("0X"))
                    .unwrap_or(trimmed);
                if hex_digits.len() != 6 {
                    return Err(ScriptError::runtime(
                        span,
                        format!("expected 6-digit hex color like \"#38BDF8\" or 0x38BDF8, got \"{s}\""),
                    ));
                }
                u32::from_str_radix(hex_digits, 16).map_err(|_| {
                    ScriptError::runtime(span, format!("invalid hex color string \"{s}\""))
                })
            }
            other => Err(ScriptError::runtime(
                span,
                format!(
                    "expected hex color (Int like 0x38BDF8 or String like \"#38BDF8\"), got {}",
                    other.type_name()
                ),
            )),
        }
    }

    /// Extracts an `i64` integer or reports a descriptive runtime type error.
    pub fn as_int(&self, span: Span, context: &str) -> Result<i64, ScriptError> {
        match self {
            Self::Int(n) => Ok(*n),
            other => Err(ScriptError::runtime(
                span,
                format!("{context} expects Int, got {}", other.type_name()),
            )),
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_display_string())
    }
}

/// Formats multiple `print(...)` arguments separated by single spaces plus a trailing newline.
pub fn format_print_line(args: &[Value]) -> String {
    let mut out = String::new();
    for (i, arg) in args.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        let _ = write!(out, "{}", arg.to_display_string());
    }
    out.push('\n');
    out
}
