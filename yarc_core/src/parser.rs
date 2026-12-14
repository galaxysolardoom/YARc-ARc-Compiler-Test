//! Tri-Script Парсер за ЯАRc / YARc v0.2.

use crate::ast::*;
use crate::glyph::YarcOp;
use crate::lexer::{Span, Token, TokenKind};
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct ParseError {
    pub message: String,
    pub span: Span,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "YARc Синтактична грешка [ред {}, кол {}]: {}", self.span.line, self.span.col, self.message)
    }
}

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self { Self { tokens, pos: 0 } }
    fn cur(&self) -> &Token { self.tokens.get(self.pos).unwrap_or_else(|| self.tokens.last().unwrap()) }
    fn peek(&self) -> &TokenKind { &self.cur().kind }
    fn advance(&mut self) -> Token {
        let t = self.cur().clone();
        if self.pos + 1 < self.tokens.len() { self.pos += 1; }
        t
    }
    fn opt_semi(&mut self) { if *self.peek() == TokenKind::Semicolon { self.advance(); } }

    fn expect(&mut self, expected: TokenKind, msg: &str) -> Result<Token, ParseError> {
        if *self.peek() == expected { Ok(self.advance()) }
        else { Err(ParseError { message: format!("{} (намерено '{}')", msg, self.cur().lexeme), span: self.cur().span }) }
    }

    fn expect_ident(&mut self, msg: &str) -> Result<String, ParseError> {
        let t = self.cur().clone();
        match t.kind {
            TokenKind::Ident(s) => { self.advance(); Ok(s) }
            TokenKind::Op(op) => { self.advance(); Ok(op.canonical().to_string()) }
            _ => Err(ParseError { message: format!("{} (намерено '{}')", msg, t.lexeme), span: t.span }),
        }
    }

    fn expect_u32(&mut self, msg: &str) -> Result<u32, ParseError> {
        let t = self.cur().clone();
        match t.kind {
            TokenKind::Int(v) if v >= 0 && v <= u32::MAX as i64 => { self.advance(); Ok(v as u32) }
            _ => Err(ParseError { message: format!("{} (намерено '{}')", msg, t.lexeme), span: t.span }),
        }
    }

    pub fn parse_program(&mut self) -> Result<Program, ParseError> {
        let mut modules = Vec::new();
        while *self.peek() != TokenKind::Eof {
            modules.push(self.parse_module()?);
        }
        Ok(Program { modules })
    }

    fn parse_module(&mut self) -> Result<ModuleDecl, ParseError> {
        let sp = self.cur().span;
        match self.peek() {
            TokenKind::Op(YarcOp::Az) => { self.advance(); }
            _ => return Err(ParseError { message: "Модулът трябва да започва с Ⰰ / ядро / az / yarc".into(), span: sp }),
        }
        let name = self.expect_ident("Очаква се име на модул")?;
        self.expect(TokenKind::LBrace, "Очаква се '{'")?;
        let mut items = Vec::new();
        while *self.peek() != TokenKind::RBrace && *self.peek() != TokenKind::Eof {
            items.push(self.parse_item()?);
        }
        self.expect(TokenKind::RBrace, "Очаква се '}'")?;
        self.opt_semi();
        Ok(ModuleDecl { name, items, span: sp })
    }

    fn parse_single_param(&mut self) -> Result<String, ParseError> {
        self.expect(TokenKind::LParen, "Очаква се '('")?;
        let param = if *self.peek() != TokenKind::RParen {
            let p = self.expect_ident("Очаква се име на параметър")?;
            // Прескачаме опционална типова анотация `: f64`
            if *self.peek() == TokenKind::Colon {
                self.advance();
                if matches!(self.peek(), TokenKind::Op(_)) { self.advance(); }
                let _ = self.expect_ident("Очаква се тип");
            }
            p
        } else {
            "x".to_string()
        };
        self.expect(TokenKind::RParen, "Очаква се ')'")?;
        // Опционален тип на връщане `-> Ⰴ f64`
        if *self.peek() == TokenKind::ThinArrow {
            self.advance();
            if matches!(self.peek(), TokenKind::Op(_)) { self.advance(); }
            let _ = self.expect_ident("Очаква се тип на връщане");
        }
        Ok(param)
    }

    fn parse_item(&mut self) -> Result<Item, ParseError> {
        let t = self.cur().clone();
        match t.kind {
            TokenKind::Op(YarcOp::Az) | TokenKind::Op(YarcOp::Zhivete) => {
                self.advance();
                let name = self.expect_ident("Очаква се име на източник")?;
                self.expect(TokenKind::Assign, "Очаква се '='")?;
                let value = self.parse_expr()?;
                self.opt_semi();
                Ok(Item::Source { name, value, span: t.span })
            }
            TokenKind::Op(YarcOp::Pokoi) => {
                self.advance();
                let name = self.expect_ident("Очаква се име на константа")?;
                self.expect(TokenKind::Assign, "Очаква се '='")?;
                let value = self.parse_expr()?;
                self.opt_semi();
                Ok(Item::Const { name, value, span: t.span })
            }
            TokenKind::Op(YarcOp::Vede) => {
                self.advance();
                let name = self.expect_ident("Очаква се име на Веди функция")?;
                let param = self.parse_single_param()?;
                let tvrdo_proof = if *self.peek() == TokenKind::Op(YarcOp::Tvrdo) {
                    self.advance();
                    self.expect(TokenKind::LParen, "Очаква се '(' за Ⱅ доказателство")?;
                    let pr = self.parse_expr()?;
                    self.expect(TokenKind::RParen, "Очаква се ')'")?;
                    Some(pr)
                } else { None };
                self.expect(TokenKind::FatArrow, "Очаква се '=>'")?;
                let expr = self.parse_expr()?;
                self.opt_semi();
                Ok(Item::Vede { name, param, tvrdo_proof, expr, span: t.span })
            }
            TokenKind::Op(YarcOp::Dobro) => {
                self.advance();
                let name = self.expect_ident("Очаква се име на Добро предикат")?;
                let param = self.parse_single_param()?;
                self.expect(TokenKind::FatArrow, "Очаква се '=>'")?;
                let cond = self.parse_expr()?;
                self.opt_semi();
                Ok(Item::Dobro { name, param, cond, span: t.span })
            }
            TokenKind::Op(YarcOp::Mislite) => {
                self.advance();
                let name = self.expect_ident("Очаква се име на AI възел")?;
                let param = self.parse_single_param()?;
                self.expect(TokenKind::FatArrow, "Очаква се '=>'")?;
                let prompt = self.parse_expr()?;
                self.opt_semi();
                Ok(Item::Mislite { name, param, prompt, span: t.span })
            }
            TokenKind::Op(YarcOp::Synapse) => {
                self.advance();
                let name = self.expect_ident("Очаква се име на AI↔AI синапс")?;
                let param = self.parse_single_param()?;
                let (mut sender_ai, mut receiver_ai) = (0xA57E_0001u32, 0x1C47_0002u32);
                if *self.peek() == TokenKind::LBracket {
                    self.advance();
                    sender_ai = self.expect_u32("Очаква се Sender AI ID (напр. 0xA57E0001)")?;
                    self.expect(TokenKind::ThinArrow, "Очаква се '->' между Sender и Receiver AI ID")?;
                    receiver_ai = self.expect_u32("Очаква се Receiver AI ID (напр. 0x1C470002)")?;
                    self.expect(TokenKind::RBracket, "Очаква се ']'")?;
                }
                let expr = if *self.peek() == TokenKind::FatArrow {
                    self.advance();
                    self.parse_expr()?
                } else {
                    Expr::Ident(param.clone())
                };
                self.opt_semi();
                Ok(Item::SynapseNode { name, param, sender_ai, receiver_ai, expr, span: t.span })
            }
            TokenKind::Op(YarcOp::Glagoli) => {
                self.advance();
                let name = self.expect_ident("Очаква се име на Глаголи изход")?;
                let param = self.parse_single_param()?;
                self.opt_semi();
                Ok(Item::Glagoli { name, param, span: t.span })
            }
            TokenKind::Op(YarcOp::Tvrdo) => {
                self.advance();
                self.expect(TokenKind::LParen, "Очаква се '('")?;
                let condition = self.parse_expr()?;
                self.expect(TokenKind::RParen, "Очаква се ')'")?;
                self.opt_semi();
                Ok(Item::TvrdoAssert { condition, span: t.span })
            }
            TokenKind::Ident(_) => {
                let from = self.expect_ident("Очаква се изходен възел")?;
                let kind = match self.peek() {
                    TokenKind::ArcWire => { self.advance(); WireKind::Arc }
                    TokenKind::SynapseWire => { self.advance(); WireKind::Synapse }
                    _ => return Err(ParseError { message: "Очаква се канал Ⱄ➔ / --[arc]--> / ==>".into(), span: self.cur().span }),
                };
                let to = self.expect_ident("Очаква се целеви възел")?;
                self.opt_semi();
                Ok(Item::Edge { from, to, kind, span: t.span })
            }
            _ => Err(ParseError { message: format!("Неочакван елемент '{}'", t.lexeme), span: t.span }),
        }
    }

    pub fn parse_expr(&mut self) -> Result<Expr, ParseError> { self.parse_or() }

    fn parse_or(&mut self) -> Result<Expr, ParseError> {
        let mut l = self.parse_and()?;
        while *self.peek() == TokenKind::OrOr {
            self.advance();
            let r = self.parse_and()?;
            l = Expr::Binary { left: Box::new(l), op: BinOp::Or, right: Box::new(r) };
        }
        Ok(l)
    }

    fn parse_and(&mut self) -> Result<Expr, ParseError> {
        let mut l = self.parse_eq()?;
        while *self.peek() == TokenKind::AndAnd {
            self.advance();
            let r = self.parse_eq()?;
            l = Expr::Binary { left: Box::new(l), op: BinOp::And, right: Box::new(r) };
        }
        Ok(l)
    }

    fn parse_eq(&mut self) -> Result<Expr, ParseError> {
        let mut l = self.parse_cmp()?;
        loop {
            let op = match self.peek() {
                TokenKind::EqEq => BinOp::Eq,
                TokenKind::NotEq => BinOp::NotEq,
                _ => break,
            };
            self.advance();
            let r = self.parse_cmp()?;
            l = Expr::Binary { left: Box::new(l), op, right: Box::new(r) };
        }
        Ok(l)
    }

    fn parse_cmp(&mut self) -> Result<Expr, ParseError> {
        let mut l = self.parse_term()?;
        loop {
            let op = match self.peek() {
                TokenKind::Lt => BinOp::Lt,
                TokenKind::Le => BinOp::Le,
                TokenKind::Gt => BinOp::Gt,
                TokenKind::Ge => BinOp::Ge,
                _ => break,
            };
            self.advance();
            let r = self.parse_term()?;
            l = Expr::Binary { left: Box::new(l), op, right: Box::new(r) };
        }
        Ok(l)
    }

    fn parse_term(&mut self) -> Result<Expr, ParseError> {
        let mut l = self.parse_factor()?;
        loop {
            let op = match self.peek() {
                TokenKind::Plus => BinOp::Add,
                TokenKind::Minus => BinOp::Sub,
                _ => break,
            };
            self.advance();
            let r = self.parse_factor()?;
            l = Expr::Binary { left: Box::new(l), op, right: Box::new(r) };
        }
        Ok(l)
    }

    fn parse_factor(&mut self) -> Result<Expr, ParseError> {
        let mut l = self.parse_unary()?;
        loop {
            let op = match self.peek() {
                TokenKind::Star => BinOp::Mul,
                TokenKind::Slash => BinOp::Div,
                TokenKind::Percent => BinOp::Rem,
                _ => break,
            };
            self.advance();
            let r = self.parse_unary()?;
            l = Expr::Binary { left: Box::new(l), op, right: Box::new(r) };
        }
        Ok(l)
    }

    fn parse_unary(&mut self) -> Result<Expr, ParseError> {
        match self.peek() {
            TokenKind::Minus => { self.advance(); Ok(Expr::Unary { op: UnaryOp::Neg, expr: Box::new(self.parse_unary()?) }) }
            TokenKind::Bang => { self.advance(); Ok(Expr::Unary { op: UnaryOp::Not, expr: Box::new(self.parse_unary()?) }) }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> Result<Expr, ParseError> {
        let t = self.cur().clone();
        match t.kind {
            TokenKind::Int(v) => { self.advance(); Ok(Expr::Int(v)) }
            TokenKind::Float(v) => { self.advance(); Ok(Expr::Float(v)) }
            TokenKind::Bool(b) => { self.advance(); Ok(Expr::Bool(b)) }
            TokenKind::StringLit(s) => { self.advance(); Ok(Expr::String(s)) }
            TokenKind::Ident(name) => {
                self.advance();
                if *self.peek() == TokenKind::LParen {
                    self.advance();
                    let mut args = Vec::new();
                    while *self.peek() != TokenKind::RParen && *self.peek() != TokenKind::Eof {
                        args.push(self.parse_expr()?);
                        if *self.peek() == TokenKind::Comma { self.advance(); } else { break; }
                    }
                    self.expect(TokenKind::RParen, "Очаква се ')'")?;
                    Ok(Expr::Call { callee: name, args })
                } else {
                    Ok(Expr::Ident(name))
                }
            }
            TokenKind::LParen => {
                self.advance();
                let e = self.parse_expr()?;
                self.expect(TokenKind::RParen, "Очаква се ')'")?;
                Ok(e)
            }
            _ => Err(ParseError { message: format!("Неочакван токен '{}'", t.lexeme), span: t.span }),
        }
    }
}
