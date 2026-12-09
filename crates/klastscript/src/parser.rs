// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Recursive-descent parser turning [`Token`] streams into a KlastScript [`Program`] AST.

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::ast::{BinOp, Expr, Program, Stmt, UnaryOp};
use crate::lexer::{Token, TokenKind, tokenize};
use crate::value::{ScriptError, Span};

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.pos.min(self.tokens.len() - 1)]
    }

    fn peek_kind(&self) -> &TokenKind {
        &self.peek().kind
    }

    fn advance(&mut self) -> Token {
        let tok = self.peek().clone();
        if self.pos + 1 < self.tokens.len() {
            self.pos += 1;
        }
        tok
    }

    fn eat_semicolons(&mut self) {
        while matches!(self.peek_kind(), TokenKind::Semicolon) {
            self.advance();
        }
    }

    fn expect_ident(&mut self, what: &str) -> Result<(String, Span), ScriptError> {
        let tok = self.peek().clone();
        if let TokenKind::Ident(name) = tok.kind {
            self.advance();
            Ok((name, tok.span))
        } else {
            Err(ScriptError::syntax(
                tok.span,
                format!("expected {what}, found {}", Self::describe_kind(&tok.kind)),
            ))
        }
    }

    fn expect(&mut self, expected: &TokenKind, label: &str) -> Result<Span, ScriptError> {
        let tok = self.peek().clone();
        if &tok.kind == expected {
            self.advance();
            Ok(tok.span)
        } else {
            Err(ScriptError::syntax(
                tok.span,
                format!("expected {label}, found {}", Self::describe_kind(&tok.kind)),
            ))
        }
    }

    fn describe_kind(kind: &TokenKind) -> String {
        match kind {
            TokenKind::Int(n) => format!("integer '{n}'"),
            TokenKind::Str(s) => format!("string \"{s}\""),
            TokenKind::Ident(s) => format!("identifier '{s}'"),
            TokenKind::Let => String::from("'let'"),
            TokenKind::Func => String::from("'func'"),
            TokenKind::Return => String::from("'return'"),
            TokenKind::If => String::from("'if'"),
            TokenKind::Then => String::from("'then'"),
            TokenKind::Else => String::from("'else'"),
            TokenKind::ElseIf => String::from("'elseif'"),
            TokenKind::While => String::from("'while'"),
            TokenKind::Do => String::from("'do'"),
            TokenKind::For => String::from("'for'"),
            TokenKind::In => String::from("'in'"),
            TokenKind::End => String::from("'end'"),
            TokenKind::And => String::from("'and'"),
            TokenKind::Or => String::from("'or'"),
            TokenKind::Not => String::from("'not'"),
            TokenKind::Break => String::from("'break'"),
            TokenKind::Continue => String::from("'continue'"),
            TokenKind::True => String::from("'true'"),
            TokenKind::False => String::from("'false'"),
            TokenKind::Null => String::from("'null'"),
            TokenKind::Plus => String::from("'+'"),
            TokenKind::Minus => String::from("'-'"),
            TokenKind::Star => String::from("'*'"),
            TokenKind::Slash => String::from("'/'"),
            TokenKind::Percent => String::from("'%'"),
            TokenKind::Assign => String::from("'='"),
            TokenKind::EqEq => String::from("'=='"),
            TokenKind::NotEq => String::from("'!='"),
            TokenKind::Lt => String::from("'<'"),
            TokenKind::LtEq => String::from("'<='"),
            TokenKind::Gt => String::from("'>'"),
            TokenKind::GtEq => String::from("'>='"),
            TokenKind::DotDot => String::from("'..'"),
            TokenKind::DotDotEq => String::from("'..='"),
            TokenKind::LParen => String::from("'('"),
            TokenKind::RParen => String::from("')'"),
            TokenKind::LBracket => String::from("'['"),
            TokenKind::RBracket => String::from("']'"),
            TokenKind::Comma => String::from("','"),
            TokenKind::Semicolon => String::from("';'"),
            TokenKind::Eof => String::from("end of file"),
        }
    }

    fn is_block_terminator(&self) -> bool {
        matches!(
            self.peek_kind(),
            TokenKind::End | TokenKind::Else | TokenKind::ElseIf | TokenKind::Eof
        )
    }

    fn parse_program(&mut self) -> Result<Program, ScriptError> {
        let mut stmts = Vec::new();
        self.eat_semicolons();
        while !matches!(self.peek_kind(), TokenKind::Eof) {
            stmts.push(self.parse_stmt()?);
            self.eat_semicolons();
        }
        Ok(Program { stmts })
    }

    fn parse_block_until_terminator(&mut self) -> Result<Vec<Stmt>, ScriptError> {
        let mut stmts = Vec::new();
        self.eat_semicolons();
        while !self.is_block_terminator() {
            stmts.push(self.parse_stmt()?);
            self.eat_semicolons();
        }
        Ok(stmts)
    }

    fn parse_stmt(&mut self) -> Result<Stmt, ScriptError> {
        let span = self.peek().span;
        match self.peek_kind() {
            TokenKind::Let => {
                self.advance();
                let (name, _) = self.expect_ident("variable name after 'let'")?;
                self.expect(&TokenKind::Assign, "'=' after variable name")?;
                let expr = self.parse_expr()?;
                Ok(Stmt::Let { name, expr, span })
            }

            TokenKind::Func => {
                self.advance();
                let (name, _) = self.expect_ident("function name after 'func'")?;
                self.expect(&TokenKind::LParen, "'(' after function name")?;
                let mut params = Vec::new();
                if !matches!(self.peek_kind(), TokenKind::RParen) {
                    loop {
                        let (param, _) = self.expect_ident("parameter name")?;
                        params.push(param);
                        if matches!(self.peek_kind(), TokenKind::Comma) {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                }
                self.expect(&TokenKind::RParen, "')' after function parameters")?;
                let body = self.parse_block_until_terminator()?;
                self.expect(&TokenKind::End, "'end' to close 'func'")?;
                Ok(Stmt::FuncDef {
                    name,
                    params,
                    body,
                    span,
                })
            }

            TokenKind::If => self.parse_if_stmt(),

            TokenKind::While => {
                self.advance();
                let cond = self.parse_expr()?;
                self.expect(&TokenKind::Do, "'do' after 'while' condition")?;
                let body = self.parse_block_until_terminator()?;
                self.expect(&TokenKind::End, "'end' to close 'while' loop")?;
                Ok(Stmt::While { cond, body, span })
            }

            TokenKind::For => {
                self.advance();
                let (var, _) = self.expect_ident("loop variable after 'for'")?;
                self.expect(&TokenKind::In, "'in' after loop variable")?;
                let first_expr = self.parse_expr()?;
                if matches!(self.peek_kind(), TokenKind::DotDot | TokenKind::DotDotEq) {
                    let inclusive = matches!(self.advance().kind, TokenKind::DotDotEq);
                    let end_expr = self.parse_expr()?;
                    self.expect(&TokenKind::Do, "'do' after 'for' range")?;
                    let body = self.parse_block_until_terminator()?;
                    self.expect(&TokenKind::End, "'end' to close 'for' loop")?;
                    Ok(Stmt::ForRange {
                        var,
                        start: first_expr,
                        end: end_expr,
                        inclusive,
                        body,
                        span,
                    })
                } else {
                    self.expect(&TokenKind::Do, "'do' after 'for' iterable")?;
                    let body = self.parse_block_until_terminator()?;
                    self.expect(&TokenKind::End, "'end' to close 'for' loop")?;
                    Ok(Stmt::ForEach {
                        var,
                        iterable: first_expr,
                        body,
                        span,
                    })
                }
            }

            TokenKind::Return => {
                self.advance();
                let has_val = !self.is_block_terminator()
                    && !matches!(self.peek_kind(), TokenKind::Semicolon);
                let expr = if has_val {
                    Some(self.parse_expr()?)
                } else {
                    None
                };
                Ok(Stmt::Return { expr, span })
            }

            TokenKind::Break => {
                self.advance();
                Ok(Stmt::Break { span })
            }

            TokenKind::Continue => {
                self.advance();
                Ok(Stmt::Continue { span })
            }

            _ => {
                let lhs = self.parse_expr()?;
                if matches!(self.peek_kind(), TokenKind::Assign) {
                    let assign_span = self.advance().span;
                    let rhs = self.parse_expr()?;
                    match lhs {
                        Expr::Var(name, _) => Ok(Stmt::Assign {
                            name,
                            expr: rhs,
                            span: assign_span,
                        }),
                        Expr::Index { target, index, .. } => {
                            if let Expr::Var(name, _) = *target {
                                Ok(Stmt::IndexAssign {
                                    name,
                                    index: *index,
                                    expr: rhs,
                                    span: assign_span,
                                })
                            } else {
                                Err(ScriptError::syntax(
                                    assign_span,
                                    "indexed assignment requires a list variable (e.g. items[0] = 42)",
                                ))
                            }
                        }
                        _ => Err(ScriptError::syntax(
                            assign_span,
                            "left side of '=' must be a variable name or list[index]",
                        )),
                    }
                } else {
                    Ok(Stmt::Expr { expr: lhs, span })
                }
            }
        }
    }

    fn parse_if_stmt(&mut self) -> Result<Stmt, ScriptError> {
        let span = self.expect(&TokenKind::If, "'if'")?;
        let first_cond = self.parse_expr()?;
        self.expect(&TokenKind::Then, "'then' after 'if' condition")?;
        let first_body = self.parse_block_until_terminator()?;

        let mut branches = Vec::new();
        branches.push((first_cond, first_body));
        let mut else_body = None;

        loop {
            match self.peek_kind() {
                TokenKind::ElseIf => {
                    self.advance();
                    let cond = self.parse_expr()?;
                    self.expect(&TokenKind::Then, "'then' after 'elseif' condition")?;
                    let body = self.parse_block_until_terminator()?;
                    branches.push((cond, body));
                }
                TokenKind::Else => {
                    self.advance();
                    // Support `else if <cond> then ...` cleanly with a single closing `end`!
                    if matches!(self.peek_kind(), TokenKind::If) {
                        self.advance();
                        let cond = self.parse_expr()?;
                        self.expect(&TokenKind::Then, "'then' after 'else if' condition")?;
                        let body = self.parse_block_until_terminator()?;
                        branches.push((cond, body));
                    } else {
                        else_body = Some(self.parse_block_until_terminator()?);
                        break;
                    }
                }
                _ => break,
            }
        }

        self.expect(&TokenKind::End, "'end' to close 'if' statement")?;
        Ok(Stmt::If {
            branches,
            else_body,
            span,
        })
    }

    fn parse_expr(&mut self) -> Result<Expr, ScriptError> {
        self.parse_or()
    }

    fn parse_or(&mut self) -> Result<Expr, ScriptError> {
        let mut expr = self.parse_and()?;
        while matches!(self.peek_kind(), TokenKind::Or) {
            let span = self.advance().span;
            let rhs = self.parse_and()?;
            expr = Expr::Binary {
                op: BinOp::Or,
                lhs: Box::new(expr),
                rhs: Box::new(rhs),
                span,
            };
        }
        Ok(expr)
    }

    fn parse_and(&mut self) -> Result<Expr, ScriptError> {
        let mut expr = self.parse_comparison()?;
        while matches!(self.peek_kind(), TokenKind::And) {
            let span = self.advance().span;
            let rhs = self.parse_comparison()?;
            expr = Expr::Binary {
                op: BinOp::And,
                lhs: Box::new(expr),
                rhs: Box::new(rhs),
                span,
            };
        }
        Ok(expr)
    }

    fn parse_comparison(&mut self) -> Result<Expr, ScriptError> {
        let mut expr = self.parse_additive()?;
        loop {
            let op = match self.peek_kind() {
                TokenKind::EqEq => Some(BinOp::Eq),
                TokenKind::NotEq => Some(BinOp::NotEq),
                TokenKind::Lt => Some(BinOp::Lt),
                TokenKind::LtEq => Some(BinOp::LtEq),
                TokenKind::Gt => Some(BinOp::Gt),
                TokenKind::GtEq => Some(BinOp::GtEq),
                _ => None,
            };
            let Some(op) = op else { break };
            let span = self.advance().span;
            let rhs = self.parse_additive()?;
            expr = Expr::Binary {
                op,
                lhs: Box::new(expr),
                rhs: Box::new(rhs),
                span,
            };
        }
        Ok(expr)
    }

    fn parse_additive(&mut self) -> Result<Expr, ScriptError> {
        let mut expr = self.parse_multiplicative()?;
        loop {
            let op = match self.peek_kind() {
                TokenKind::Plus => Some(BinOp::Add),
                TokenKind::Minus => Some(BinOp::Sub),
                _ => None,
            };
            let Some(op) = op else { break };
            let span = self.advance().span;
            let rhs = self.parse_multiplicative()?;
            expr = Expr::Binary {
                op,
                lhs: Box::new(expr),
                rhs: Box::new(rhs),
                span,
            };
        }
        Ok(expr)
    }

    fn parse_multiplicative(&mut self) -> Result<Expr, ScriptError> {
        let mut expr = self.parse_unary()?;
        loop {
            let op = match self.peek_kind() {
                TokenKind::Star => Some(BinOp::Mul),
                TokenKind::Slash => Some(BinOp::Div),
                TokenKind::Percent => Some(BinOp::Rem),
                _ => None,
            };
            let Some(op) = op else { break };
            let span = self.advance().span;
            let rhs = self.parse_unary()?;
            expr = Expr::Binary {
                op,
                lhs: Box::new(expr),
                rhs: Box::new(rhs),
                span,
            };
        }
        Ok(expr)
    }

    fn parse_unary(&mut self) -> Result<Expr, ScriptError> {
        match self.peek_kind() {
            TokenKind::Minus => {
                let span = self.advance().span;
                let rhs = self.parse_unary()?;
                Ok(Expr::Unary {
                    op: UnaryOp::Neg,
                    rhs: Box::new(rhs),
                    span,
                })
            }
            TokenKind::Not => {
                let span = self.advance().span;
                let rhs = self.parse_unary()?;
                Ok(Expr::Unary {
                    op: UnaryOp::Not,
                    rhs: Box::new(rhs),
                    span,
                })
            }
            _ => self.parse_postfix(),
        }
    }

    fn parse_postfix(&mut self) -> Result<Expr, ScriptError> {
        let mut expr = self.parse_primary()?;
        loop {
            match self.peek_kind() {
                TokenKind::LParen => {
                    let call_span = self.advance().span;
                    let Expr::Var(callee, _) = expr else {
                        return Err(ScriptError::syntax(
                            call_span,
                            "expected function name before '('",
                        ));
                    };
                    let mut args = Vec::new();
                    if !matches!(self.peek_kind(), TokenKind::RParen) {
                        loop {
                            args.push(self.parse_expr()?);
                            if matches!(self.peek_kind(), TokenKind::Comma) {
                                self.advance();
                            } else {
                                break;
                            }
                        }
                    }
                    self.expect(&TokenKind::RParen, "')' after function arguments")?;
                    expr = Expr::Call {
                        callee,
                        args,
                        span: call_span,
                    };
                }
                TokenKind::LBracket => {
                    let idx_span = self.advance().span;
                    let index = self.parse_expr()?;
                    self.expect(&TokenKind::RBracket, "']' after index expression")?;
                    expr = Expr::Index {
                        target: Box::new(expr),
                        index: Box::new(index),
                        span: idx_span,
                    };
                }
                _ => break,
            }
        }
        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expr, ScriptError> {
        let tok = self.peek().clone();
        match tok.kind {
            TokenKind::Int(n) => {
                self.advance();
                Ok(Expr::Int(n, tok.span))
            }
            TokenKind::True => {
                self.advance();
                Ok(Expr::Bool(true, tok.span))
            }
            TokenKind::False => {
                self.advance();
                Ok(Expr::Bool(false, tok.span))
            }
            TokenKind::Null => {
                self.advance();
                Ok(Expr::Null(tok.span))
            }
            TokenKind::Str(s) => {
                self.advance();
                Ok(Expr::Str(s, tok.span))
            }
            TokenKind::Ident(name) => {
                self.advance();
                Ok(Expr::Var(name, tok.span))
            }
            TokenKind::LParen => {
                self.advance();
                let inner = self.parse_expr()?;
                self.expect(&TokenKind::RParen, "')' to close grouped expression")?;
                Ok(inner)
            }
            TokenKind::LBracket => {
                self.advance();
                let mut items = Vec::new();
                if !matches!(self.peek_kind(), TokenKind::RBracket) {
                    loop {
                        items.push(self.parse_expr()?);
                        if matches!(self.peek_kind(), TokenKind::Comma) {
                            self.advance();
                            if matches!(self.peek_kind(), TokenKind::RBracket) {
                                break;
                            }
                        } else {
                            break;
                        }
                    }
                }
                self.expect(&TokenKind::RBracket, "']' to close list literal")?;
                Ok(Expr::List(items, tok.span))
            }
            other => Err(ScriptError::syntax(
                tok.span,
                format!("unexpected {} in expression", Self::describe_kind(&other)),
            )),
        }
    }
}

/// Tokenizes and parses `source` into a [`Program`] AST.
pub fn parse_program(source: &str) -> Result<Program, ScriptError> {
    let tokens = tokenize(source)?;
    let mut parser = Parser::new(tokens);
    parser.parse_program()
}
