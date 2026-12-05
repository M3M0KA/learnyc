//! # Stage 2: Parsing (Recursive Descent)
//!
//! A **parser** turns the flat `Vec<Token>` from the lexer into a structured
//! `ast::Program` tree, checking that the tokens follow `learny`'s grammar.
//!
//! We use **recursive descent**: each grammar rule is a small Rust method on
//! `Parser`, and operator precedence is encoded directly by the call hierarchy:
//!
//! ```text
//!   parse_expr
//!     └─► parse_comparison     (==, !=, <, <=, >, >=)   lowest precedence
//!           └─► parse_additive       (+, -)
//!                 └─► parse_multiplicative (*, /)
//!                       └─► parse_unary          (-x)
//!                             └─► parse_primary  (123, x, f(a), (expr))  highest
//! ```
//!
//! Because `parse_additive` calls `parse_multiplicative` for its operands,
//! `*` and `/` naturally bind tighter than `+` and `-`!

use crate::ast::{BinOp, Expr, Function, Program, Stmt};
use crate::lexer::{Token, TokenKind};

/// Parses a token stream into an `ast::Program`.
pub fn parse(tokens: Vec<Token>) -> Result<Program, String> {
    let mut parser = Parser { tokens, pos: 0 };
    parser.parse_program()
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    /// Returns the current token without consuming it.
    fn peek(&self) -> &Token {
        self.tokens
            .get(self.pos)
            .unwrap_or_else(|| self.tokens.last().expect("lexer always appends Eof"))
    }

    /// Returns the kind of the current token.
    fn peek_kind(&self) -> &TokenKind {
        &self.peek().kind
    }

    /// Looks ahead 1 token past the current token (used to distinguish `x = ...`
    /// from syntax errors or future expressions).
    fn peek_next_kind(&self) -> Option<&TokenKind> {
        self.tokens.get(self.pos + 1).map(|t| &t.kind)
    }

    /// Consumes and returns the current token, advancing `pos`.
    fn advance(&mut self) -> Token {
        let tok = self.peek().clone();
        if self.pos + 1 < self.tokens.len() {
            self.pos += 1;
        }
        tok
    }

    /// Verifies that the current token matches `expected`, then consumes it.
    fn expect(&mut self, expected: &TokenKind) -> Result<Token, String> {
        let tok = self.peek().clone();
        if &tok.kind == expected {
            self.advance();
            Ok(tok)
        } else {
            Err(format!(
                "Line {}: expected {:?}, found {:?}",
                tok.line, expected, tok.kind
            ))
        }
    }

    /// Consumes an `Ident` token and returns its name.
    fn expect_ident(&mut self) -> Result<String, String> {
        let tok = self.peek().clone();
        match tok.kind {
            TokenKind::Ident(name) => {
                self.advance();
                Ok(name)
            }
            other => Err(format!(
                "Line {}: expected identifier, found {:?}",
                tok.line, other
            )),
        }
    }

    // -------------------------------------------------------------------------
    // Top-level & Statements
    // -------------------------------------------------------------------------

    /// `program := function* EOF`
    fn parse_program(&mut self) -> Result<Program, String> {
        let mut functions = Vec::new();
        while *self.peek_kind() != TokenKind::Eof {
            functions.push(self.parse_function()?);
        }
        Ok(Program { functions })
    }

    /// `function := "fn" IDENT "(" (IDENT ("," IDENT)*)? ")" block`
    fn parse_function(&mut self) -> Result<Function, String> {
        self.expect(&TokenKind::Fn)?;
        let name = self.expect_ident()?;
        self.expect(&TokenKind::LParen)?;

        let mut params = Vec::new();
        if *self.peek_kind() != TokenKind::RParen {
            params.push(self.expect_ident()?);
            while *self.peek_kind() == TokenKind::Comma {
                self.advance();
                params.push(self.expect_ident()?);
            }
        }
        self.expect(&TokenKind::RParen)?;

        let body = self.parse_block()?;
        Ok(Function { name, params, body })
    }

    /// `block := "{" stmt* "}"`
    fn parse_block(&mut self) -> Result<Vec<Stmt>, String> {
        self.expect(&TokenKind::LBrace)?;
        let mut stmts = Vec::new();
        while *self.peek_kind() != TokenKind::RBrace {
            if *self.peek_kind() == TokenKind::Eof {
                return Err(format!(
                    "Line {}: unexpected end of file inside block (missing '}}')",
                    self.peek().line
                ));
            }
            stmts.push(self.parse_stmt()?);
        }
        self.expect(&TokenKind::RBrace)?;
        Ok(stmts)
    }

    /// Parses a single statement.
    fn parse_stmt(&mut self) -> Result<Stmt, String> {
        match self.peek_kind().clone() {
            TokenKind::Let => self.parse_let(),
            TokenKind::Print => self.parse_print(),
            TokenKind::If => self.parse_if(),
            TokenKind::While => self.parse_while(),
            TokenKind::Return => self.parse_return(),
            TokenKind::Ident(_) if self.peek_next_kind() == Some(&TokenKind::Eq) => {
                self.parse_assign()
            }
            other => Err(format!(
                "Line {}: expected statement, found {:?}",
                self.peek().line,
                other
            )),
        }
    }

    /// `"let" IDENT "=" expr ";"`
    fn parse_let(&mut self) -> Result<Stmt, String> {
        self.expect(&TokenKind::Let)?;
        let name = self.expect_ident()?;
        self.expect(&TokenKind::Eq)?;
        let value = self.parse_expr()?;
        self.expect(&TokenKind::Semicolon)?;
        Ok(Stmt::Let { name, value })
    }

    /// `IDENT "=" expr ";"`
    fn parse_assign(&mut self) -> Result<Stmt, String> {
        let name = self.expect_ident()?;
        self.expect(&TokenKind::Eq)?;
        let value = self.parse_expr()?;
        self.expect(&TokenKind::Semicolon)?;
        Ok(Stmt::Assign { name, value })
    }

    /// `"print" "(" expr ")" ";"`
    fn parse_print(&mut self) -> Result<Stmt, String> {
        self.expect(&TokenKind::Print)?;
        self.expect(&TokenKind::LParen)?;
        let value = self.parse_expr()?;
        self.expect(&TokenKind::RParen)?;
        self.expect(&TokenKind::Semicolon)?;
        Ok(Stmt::Print(value))
    }

    /// `"if" expr block ("else" block)?`
    fn parse_if(&mut self) -> Result<Stmt, String> {
        self.expect(&TokenKind::If)?;
        let cond = self.parse_expr()?;
        let then_body = self.parse_block()?;
        let else_body = if *self.peek_kind() == TokenKind::Else {
            self.advance();
            self.parse_block()?
        } else {
            Vec::new()
        };
        Ok(Stmt::If {
            cond,
            then_body,
            else_body,
        })
    }

    /// `"while" expr block`
    fn parse_while(&mut self) -> Result<Stmt, String> {
        self.expect(&TokenKind::While)?;
        let cond = self.parse_expr()?;
        let body = self.parse_block()?;
        Ok(Stmt::While { cond, body })
    }

    /// `"return" expr ";"`
    fn parse_return(&mut self) -> Result<Stmt, String> {
        self.expect(&TokenKind::Return)?;
        let value = self.parse_expr()?;
        self.expect(&TokenKind::Semicolon)?;
        Ok(Stmt::Return(value))
    }

    // -------------------------------------------------------------------------
    // Expressions (ordered from lowest precedence to highest precedence)
    // -------------------------------------------------------------------------

    fn parse_expr(&mut self) -> Result<Expr, String> {
        self.parse_comparison()
    }

    /// `additive (("==" | "!=" | "<" | "<=" | ">" | ">=") additive)*`
    fn parse_comparison(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_additive()?;
        loop {
            let op = match self.peek_kind() {
                TokenKind::EqEq => BinOp::Eq,
                TokenKind::BangEq => BinOp::Ne,
                TokenKind::Lt => BinOp::Lt,
                TokenKind::LtEq => BinOp::Le,
                TokenKind::Gt => BinOp::Gt,
                TokenKind::GtEq => BinOp::Ge,
                _ => break,
            };
            self.advance();
            let rhs = self.parse_additive()?;
            expr = Expr::Binary {
                op,
                lhs: Box::new(expr),
                rhs: Box::new(rhs),
            };
        }
        Ok(expr)
    }

    /// `multiplicative (("+" | "-") multiplicative)*`
    fn parse_additive(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_multiplicative()?;
        loop {
            let op = match self.peek_kind() {
                TokenKind::Plus => BinOp::Add,
                TokenKind::Minus => BinOp::Sub,
                _ => break,
            };
            self.advance();
            let rhs = self.parse_multiplicative()?;
            expr = Expr::Binary {
                op,
                lhs: Box::new(expr),
                rhs: Box::new(rhs),
            };
        }
        Ok(expr)
    }

    /// `unary (("*" | "/") unary)*`
    fn parse_multiplicative(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_unary()?;
        loop {
            let op = match self.peek_kind() {
                TokenKind::Star => BinOp::Mul,
                TokenKind::Slash => BinOp::Div,
                _ => break,
            };
            self.advance();
            let rhs = self.parse_unary()?;
            expr = Expr::Binary {
                op,
                lhs: Box::new(expr),
                rhs: Box::new(rhs),
            };
        }
        Ok(expr)
    }

    /// `"-" unary | primary`
    fn parse_unary(&mut self) -> Result<Expr, String> {
        if *self.peek_kind() == TokenKind::Minus {
            self.advance();
            let inner = self.parse_unary()?;
            return Ok(Expr::UnaryNeg(Box::new(inner)));
        }
        self.parse_primary()
    }

    /// `INT | IDENT "(" args ")" | IDENT | "(" expr ")"`
    fn parse_primary(&mut self) -> Result<Expr, String> {
        let tok = self.peek().clone();
        match tok.kind {
            TokenKind::Int(n) => {
                self.advance();
                Ok(Expr::Int(n))
            }
            TokenKind::Ident(name) => {
                self.advance();
                // If followed by `(`, this is a function call: `name(arg1, arg2)`.
                if *self.peek_kind() == TokenKind::LParen {
                    self.advance();
                    let mut args = Vec::new();
                    if *self.peek_kind() != TokenKind::RParen {
                        args.push(self.parse_expr()?);
                        while *self.peek_kind() == TokenKind::Comma {
                            self.advance();
                            args.push(self.parse_expr()?);
                        }
                    }
                    self.expect(&TokenKind::RParen)?;
                    Ok(Expr::Call { name, args })
                } else {
                    Ok(Expr::Var(name))
                }
            }
            TokenKind::LParen => {
                self.advance();
                let expr = self.parse_expr()?;
                self.expect(&TokenKind::RParen)?;
                Ok(expr)
            }
            other => Err(format!(
                "Line {}: expected expression, found {:?}",
                tok.line, other
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::tokenize;

    #[test]
    fn respects_operator_precedence() {
        let tokens = tokenize("fn main() { return 1 + 2 * 3; }").unwrap();
        let prog = parse(tokens).unwrap();
        assert_eq!(
            prog.functions[0].body[0],
            Stmt::Return(Expr::Binary {
                op: BinOp::Add,
                lhs: Box::new(Expr::Int(1)),
                rhs: Box::new(Expr::Binary {
                    op: BinOp::Mul,
                    lhs: Box::new(Expr::Int(2)),
                    rhs: Box::new(Expr::Int(3)),
                }),
            })
        );
    }

    #[test]
    fn reports_line_number_on_syntax_error() {
        let tokens = tokenize("fn main() {\n  let x = ;\n}").unwrap();
        let err = parse(tokens).unwrap_err();
        assert!(err.starts_with("Line 2:"));
    }
}
