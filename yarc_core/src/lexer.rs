//! Tri-Script UTF-8 Лексер за ЯАRc / YARc v0.2.
//! Разпознава Глаголица (`Ⰰ..Ⱏ`), Кирилски ЯАRc (`ядро`, `веди`, `твърдо`), Каноничен ASCII (`az`, `vede`, `synapse`)
//! и Zero-Copy мостови канали (`Ⱄ➔`, `Ⱄ->`, `--[slovo]-->`, `--[arc]-->`, `==>`).

use crate::glyph::{is_glagolitic_char, YarcOp};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub line: usize,
    pub col: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Op(YarcOp),
    /// Реактивен канал Слово / Дъга (`Ⱄ➔`, `Ⱄ->`, `--[slovo]-->`, `--[arc]-->`)
    ArcWire,
    /// Ултра-бърз AI ↔ AI Синаптичен канал (`==>`)
    SynapseWire,
    Ident(String),
    Int(i64),
    Float(f64),
    StringLit(String),
    Bool(bool),
    FatArrow,   // =>
    ThinArrow,  // ->
    Assign,     // =
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    EqEq,
    NotEq,
    Lt,
    Le,
    Gt,
    Ge,
    AndAnd,
    OrOr,
    Bang,
    LBrace,
    RBrace,
    LParen,
    RParen,
    LBracket,
    RBracket,
    Comma,
    Colon,
    Semicolon,
    Dot,
    Eof,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
    pub lexeme: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LexError {
    pub message: String,
    pub span: Span,
}

impl fmt::Display for LexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "YARc Лексикална грешка [ред {}, кол {}]: {}", self.span.line, self.span.col, self.message)
    }
}

pub struct Lexer<'a> {
    src: &'a str,
    chars: Vec<(usize, char)>,
    pos: usize,
    line: usize,
    col: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(src: &'a str) -> Self {
        Self {
            src,
            chars: src.char_indices().collect(),
            pos: 0,
            line: 1,
            col: 1,
        }
    }

    fn peek(&self) -> Option<char> { self.chars.get(self.pos).map(|&(_, c)| c) }
    fn peek_next(&self) -> Option<char> { self.chars.get(self.pos + 1).map(|&(_, c)| c) }
    fn offset(&self) -> usize { self.chars.get(self.pos).map(|&(i, _)| i).unwrap_or(self.src.len()) }
    fn rem(&self) -> &'a str { &self.src[self.offset()..] }

    fn advance(&mut self) -> Option<char> {
        let (_, c) = self.chars.get(self.pos).copied()?;
        self.pos += 1;
        if c == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(c)
    }

    fn skip_ws(&mut self) -> Result<(), LexError> {
        loop {
            while let Some(c) = self.peek() {
                if c.is_whitespace() { self.advance(); } else { break; }
            }
            if self.peek() == Some('/') && self.peek_next() == Some('/') {
                while let Some(c) = self.advance() {
                    if c == '\n' { break; }
                }
                continue;
            }
            if self.peek() == Some('/') && self.peek_next() == Some('*') {
                let sp = Span { line: self.line, col: self.col };
                self.advance(); self.advance();
                let mut closed = false;
                while self.peek().is_some() {
                    if self.peek() == Some('*') && self.peek_next() == Some('/') {
                        self.advance(); self.advance();
                        closed = true;
                        break;
                    }
                    self.advance();
                }
                if !closed {
                    return Err(LexError { message: "Незатворен коментар /* ... */".into(), span: sp });
                }
                continue;
            }
            break;
        }
        Ok(())
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>, LexError> {
        let mut out = Vec::new();
        loop {
            self.skip_ws()?;
            let sp = Span { line: self.line, col: self.col };
            let start = self.offset();
            let Some(ch) = self.peek() else {
                out.push(Token { kind: TokenKind::Eof, span: sp, lexeme: String::new() });
                break;
            };

            // 1. Многосимволни мостови канали: `--[slovo]-->`, `--[arc]-->`, `==>`
            if self.rem().starts_with("--[slovo]-->") {
                for _ in 0..12 { self.advance(); }
                out.push(Token { kind: TokenKind::ArcWire, span: sp, lexeme: "--[slovo]-->".into() });
                continue;
            }
            if self.rem().starts_with("--[arc]-->") {
                for _ in 0..10 { self.advance(); }
                out.push(Token { kind: TokenKind::ArcWire, span: sp, lexeme: "--[arc]-->".into() });
                continue;
            }
            if self.rem().starts_with("==>") {
                for _ in 0..3 { self.advance(); }
                out.push(Token { kind: TokenKind::SynapseWire, span: sp, lexeme: "==>".into() });
                continue;
            }

            // 2. Глаголически глиф
            if is_glagolitic_char(ch) {
                if let Some(op) = YarcOp::from_glyph(ch) {
                    self.advance();
                    if op == YarcOp::Slovo {
                        if matches!(self.peek(), Some('➔') | Some('→')) {
                            self.advance();
                            out.push(Token { kind: TokenKind::ArcWire, span: sp, lexeme: self.src[start..self.offset()].into() });
                            continue;
                        }
                        if self.peek() == Some('-') && self.peek_next() == Some('>') {
                            self.advance(); self.advance();
                            out.push(Token { kind: TokenKind::ArcWire, span: sp, lexeme: self.src[start..self.offset()].into() });
                            continue;
                        }
                    }
                    out.push(Token { kind: TokenKind::Op(op), span: sp, lexeme: ch.to_string() });
                    continue;
                }
                return Err(LexError { message: format!("Неподдържан глиф '{}'", ch), span: sp });
            }

            // 3. Низ
            if ch == '"' {
                self.advance();
                let mut s = String::new();
                let mut closed = false;
                while let Some(c) = self.advance() {
                    if c == '"' { closed = true; break; }
                    if c == '\\' {
                        match self.advance() {
                            Some('n') => s.push('\n'),
                            Some('t') => s.push('\t'),
                            Some('"') => s.push('"'),
                            Some('\\') => s.push('\\'),
                            Some(x) => s.push(x),
                            None => break,
                        }
                    } else {
                        s.push(c);
                    }
                }
                if !closed {
                    return Err(LexError { message: "Незатворен текстов низ".into(), span: sp });
                }
                out.push(Token { kind: TokenKind::StringLit(s), span: sp, lexeme: self.src[start..self.offset()].into() });
                continue;
            }

            // 4. Числа (поддържа и 0xHEX за AI ID-та като 0xA57E0001!)
            if ch.is_ascii_digit() {
                if ch == '0' && matches!(self.peek_next(), Some('x') | Some('X')) {
                    self.advance(); self.advance();
                    let hex_start = self.offset();
                    while let Some(c) = self.peek() {
                        if c.is_ascii_hexdigit() || c == '_' { self.advance(); } else { break; }
                    }
                    let clean: String = self.src[hex_start..self.offset()].chars().filter(|&c| c != '_').collect();
                    let v = i64::from_str_radix(&clean, 16).map_err(|_| LexError { message: format!("Невалидно 0x число: {}", clean), span: sp })?;
                    out.push(Token { kind: TokenKind::Int(v), span: sp, lexeme: self.src[start..self.offset()].into() });
                    continue;
                }
                let mut is_float = false;
                while let Some(c) = self.peek() {
                    if c.is_ascii_digit() || c == '_' {
                        self.advance();
                    } else if c == '.' && !is_float && self.peek_next().map_or(false, |n| n.is_ascii_digit()) {
                        is_float = true;
                        self.advance();
                    } else {
                        break;
                    }
                }
                let raw = &self.src[start..self.offset()];
                let clean: String = raw.chars().filter(|&c| c != '_').collect();
                let kind = if is_float {
                    TokenKind::Float(clean.parse().map_err(|_| LexError { message: format!("Невалидно число {}", raw), span: sp })?)
                } else {
                    TokenKind::Int(clean.parse().map_err(|_| LexError { message: format!("Невалидно число {}", raw), span: sp })?)
                };
                out.push(Token { kind, span: sp, lexeme: raw.into() });
                continue;
            }

            // 5. Идентификатори и Tri-Script ключови думи
            if !is_glagolitic_char(ch) && (ch.is_alphabetic() || ch == '_') {
                while let Some(c) = self.peek() {
                    if !is_glagolitic_char(c) && (c.is_alphanumeric() || c == '_') {
                        self.advance();
                    } else {
                        break;
                    }
                }
                let word = &self.src[start..self.offset()];
                let kind = if let Some(op) = YarcOp::from_keyword(word) {
                    TokenKind::Op(op)
                } else {
                    match word {
                        "true" | "истина" => TokenKind::Bool(true),
                        "false" | "лъжа" => TokenKind::Bool(false),
                        _ => TokenKind::Ident(word.to_string()),
                    }
                };
                out.push(Token { kind, span: sp, lexeme: word.into() });
                continue;
            }

            // 6. Оператори и разделители
            self.advance();
            let kind = match ch {
                '=' => if self.peek() == Some('>') { self.advance(); TokenKind::FatArrow }
                       else if self.peek() == Some('=') { self.advance(); TokenKind::EqEq }
                       else { TokenKind::Assign },
                '-' => if self.peek() == Some('>') { self.advance(); TokenKind::ThinArrow } else { TokenKind::Minus },
                '!' => if self.peek() == Some('=') { self.advance(); TokenKind::NotEq } else { TokenKind::Bang },
                '<' => if self.peek() == Some('=') { self.advance(); TokenKind::Le } else { TokenKind::Lt },
                '>' => if self.peek() == Some('=') { self.advance(); TokenKind::Ge } else { TokenKind::Gt },
                '&' if self.peek() == Some('&') => { self.advance(); TokenKind::AndAnd }
                '|' if self.peek() == Some('|') => { self.advance(); TokenKind::OrOr }
                '+' => TokenKind::Plus,
                '*' => TokenKind::Star,
                '/' => TokenKind::Slash,
                '%' => TokenKind::Percent,
                '{' => TokenKind::LBrace,
                '}' => TokenKind::RBrace,
                '(' => TokenKind::LParen,
                ')' => TokenKind::RParen,
                '[' => TokenKind::LBracket,
                ']' => TokenKind::RBracket,
                ',' => TokenKind::Comma,
                ':' => TokenKind::Colon,
                ';' => TokenKind::Semicolon,
                '.' => TokenKind::Dot,
                other => return Err(LexError { message: format!("Неочакван символ '{}'", other), span: sp }),
            };
            out.push(Token { kind, span: sp, lexeme: self.src[start..self.offset()].into() });
        }
        Ok(out)
    }
}
