// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! # `klastos-klastscript`
//!
//! Educational, Pascal/Lua-inspired `#![no_std]` + `alloc` interpreted language for KlastOS:
//! - [`lexer`]: UTF-8 tokenizer with `--` comments, hex/decimal integers, and REPL block detection.
//! - [`parser`]: Recursive-descent AST parser (`let`, `func..end`, `if..then..else..end`,
//!   `while..do..end`, `for i in 0..10 do..end`).
//! - [`vm`]: Stack-bytecode compiler and cooperative 256-step [`KlastScriptVm`] with resumable
//!   host actor calls (`print`, `input`, `sleep_ms`, `gpio_mode`, `gpio_write`, `gpio_read`,
//!   and `canvas_*` 2D window graphics).

#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

extern crate alloc;

pub mod ast;
pub mod lexer;
pub mod parser;
pub mod value;
pub mod vm;

pub use ast::{BinOp, Expr, Program, Stmt, UnaryOp};
pub use lexer::{ReplLineStatus, Token, TokenKind, check_repl_completeness, tokenize};
pub use parser::parse_program;
pub use value::{ScriptError, ScriptErrorKind, Span, Value};
pub use vm::{
    CanvasOp, DEFAULT_STEP_BUDGET, ExecutionState, HostRequest, KlastScriptVm, MAX_CALL_DEPTH,
    MAX_LIST_LEN, VmStepOutcome,
};
