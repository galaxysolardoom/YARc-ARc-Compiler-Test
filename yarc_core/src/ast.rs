//! AST за ЯАRc / YARc v0.2 — включва реактивни SIMD потоци и AI↔AI Синапси (`Ⱏ` / `synapse`).

use crate::lexer::Span;

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub modules: Vec<ModuleDecl>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ModuleDecl {
    pub name: String,
    pub items: Vec<Item>,
    pub span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WireKind {
    /// Стандартен Zero-Copy поточен канал (`Ⱄ➔` / `--[arc]-->` / `--[slovo]-->`)
    Arc,
    /// Ултра-бърз 128-байтов AI ↔ AI Синапс (`==>`)
    Synapse,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    Source { name: String, value: Expr, span: Span },
    Const { name: String, value: Expr, span: Span },
    Vede {
        name: String,
        param: String,
        tvrdo_proof: Option<Expr>,
        expr: Expr,
        span: Span,
    },
    Dobro {
        name: String,
        param: String,
        cond: Expr,
        span: Span,
    },
    Mislite {
        name: String,
        param: String,
        prompt: Expr,
        span: Span,
    },
    /// Директен AI ↔ AI Синапс (напр. `Ⱏ мост_иhti(x) [0xA57E0001 -> 0x1C470002] => x;`)
    SynapseNode {
        name: String,
        param: String,
        sender_ai: u32,
        receiver_ai: u32,
        expr: Expr,
        span: Span,
    },
    Glagoli {
        name: String,
        param: String,
        span: Span,
    },
    TvrdoAssert {
        condition: Expr,
        span: Span,
    },
    Edge {
        from: String,
        to: String,
        kind: WireKind,
        span: Span,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add, Sub, Mul, Div, Rem,
    Eq, NotEq, Lt, Le, Gt, Ge,
    And, Or,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp { Neg, Not }

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Int(i64),
    Float(f64),
    Bool(bool),
    String(String),
    Ident(String),
    Unary { op: UnaryOp, expr: Box<Expr> },
    Binary { left: Box<Expr>, op: BinOp, right: Box<Expr> },
    Call { callee: String, args: Vec<Expr> },
}
