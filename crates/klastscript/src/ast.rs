// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Abstract Syntax Tree (AST) nodes for **KlastScript**.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use crate::value::Span;

/// Parsed KlastScript program or REPL block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    /// Top-level statements in source order.
    pub stmts: Vec<Stmt>,
}

/// Statement node in the KlastScript AST.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stmt {
    /// `let <name> = <expr>`
    Let {
        /// Variable identifier.
        name: String,
        /// Initializer expression.
        expr: Expr,
        /// Source location.
        span: Span,
    },
    /// `<name> = <expr>`
    Assign {
        /// Existing variable identifier.
        name: String,
        /// Assigned value expression.
        expr: Expr,
        /// Source location.
        span: Span,
    },
    /// `<name>[<index>] = <expr>`
    IndexAssign {
        /// Target list variable identifier.
        name: String,
        /// 0-based element index expression.
        index: Expr,
        /// Replacement element expression.
        expr: Expr,
        /// Source location.
        span: Span,
    },
    /// `func <name>(<params>) <body> end`
    FuncDef {
        /// Function identifier.
        name: String,
        /// Ordered parameter names.
        params: Vec<String>,
        /// Function body statements.
        body: Vec<Stmt>,
        /// Source location.
        span: Span,
    },
    /// `if <cond> then <body> [elseif <cond> then <body> ...] [else <else_body>] end`
    If {
        /// Conditional `(condition, body)` branches.
        branches: Vec<(Expr, Vec<Stmt>)>,
        /// Optional fallback `else` block.
        else_body: Option<Vec<Stmt>>,
        /// Source location.
        span: Span,
    },
    /// `while <cond> do <body> end`
    While {
        /// Loop continuation condition.
        cond: Expr,
        /// Loop body statements.
        body: Vec<Stmt>,
        /// Source location.
        span: Span,
    },
    /// `for <var> in <start>..<end> do <body> end` (or `..=`)
    ForRange {
        /// Loop induction variable name.
        var: String,
        /// Range start expression.
        start: Expr,
        /// Range end expression.
        end: Expr,
        /// `true` for `..=` inclusive upper bound, `false` for `..` exclusive upper bound.
        inclusive: bool,
        /// Loop body statements.
        body: Vec<Stmt>,
        /// Source location.
        span: Span,
    },
    /// `for <var> in <iterable> do <body> end`
    ForEach {
        /// Loop element variable name.
        var: String,
        /// List or string iterable expression.
        iterable: Expr,
        /// Loop body statements.
        body: Vec<Stmt>,
        /// Source location.
        span: Span,
    },
    /// `return [<expr>]`
    Return {
        /// Optional return value (`None` returns `null`).
        expr: Option<Expr>,
        /// Source location.
        span: Span,
    },
    /// `break`
    Break {
        /// Source location.
        span: Span,
    },
    /// `continue`
    Continue {
        /// Source location.
        span: Span,
    },
    /// Bare expression statement (`print("hi")` or `2 + 2` in REPL).
    Expr {
        /// Evaluated expression.
        expr: Expr,
        /// Source location.
        span: Span,
    },
}

/// Unary prefix operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    /// Arithmetic negation (`-x`).
    Neg,
    /// Logical negation (`not x`).
    Not,
}

/// Binary infix operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    /// `+` (integer addition or string concatenation).
    Add,
    /// `-`
    Sub,
    /// `*`
    Mul,
    /// `/`
    Div,
    /// `%`
    Rem,
    /// `==`
    Eq,
    /// `!=`
    NotEq,
    /// `<`
    Lt,
    /// `<=`
    LtEq,
    /// `>`
    Gt,
    /// `>=`
    GtEq,
    /// `and` (short-circuit logical AND).
    And,
    /// `or` (short-circuit logical OR).
    Or,
}

/// Expression node in the KlastScript AST.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    /// Integer literal.
    Int(i64, Span),
    /// Boolean literal.
    Bool(bool, Span),
    /// String literal.
    Str(String, Span),
    /// `null` literal.
    Null(Span),
    /// List literal (`[a, b, c]`).
    List(Vec<Expr>, Span),
    /// Variable lookup.
    Var(String, Span),
    /// Prefix unary operation (`-x`, `not flag`).
    Unary {
        /// Operator (`-` or `not`).
        op: UnaryOp,
        /// Operand expression.
        rhs: Box<Expr>,
        /// Source location.
        span: Span,
    },
    /// Infix binary operation (`a + b`, `x < 10`, `p and q`).
    Binary {
        /// Operator.
        op: BinOp,
        /// Left-hand operand.
        lhs: Box<Expr>,
        /// Right-hand operand.
        rhs: Box<Expr>,
        /// Source location.
        span: Span,
    },
    /// Function or built-in invocation (`name(arg1, arg2)`).
    Call {
        /// Function or built-in name.
        callee: String,
        /// Positional argument expressions.
        args: Vec<Expr>,
        /// Source location.
        span: Span,
    },
    /// List or string element indexing (`target[index]`).
    Index {
        /// List or string expression.
        target: Box<Expr>,
        /// 0-based index expression.
        index: Box<Expr>,
        /// Source location.
        span: Span,
    },
}

impl Expr {
    /// Returns the source [`Span`] of this expression node.
    pub fn span(&self) -> Span {
        match self {
            Self::Int(_, s)
            | Self::Bool(_, s)
            | Self::Str(_, s)
            | Self::Null(s)
            | Self::List(_, s)
            | Self::Var(_, s)
            | Self::Unary { span: s, .. }
            | Self::Binary { span: s, .. }
            | Self::Call { span: s, .. }
            | Self::Index { span: s, .. } => *s,
        }
    }
}
