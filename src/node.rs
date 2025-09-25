use crate::token::Token;

pub enum Expr {
    Assign(Token, Box<Expr>),
    Bianry(Box<Expr>, Token, Box<Expr>),
    Logical(Box<Expr>, Token, Box<Expr>),
    Unary(Token, Box<Expr>),
    Call {
        callee: Box<Expr>,
        paren: Token,
        arguments: Vec<Expr>,
    },
    Variable(String),
    Grouping(Box<Expr>), // "(" Expr ")"
    String(String),
    Int(i128),
    Float(f64),
}

pub struct VarDecl {
    name: String,
    typ: Option<Token>,
}
pub struct FunDecl {
    name: String,
    args: Vec<VarDecl>,
    body: Vec<Stmt>,
}
pub enum Range {
    Exclusive {
        start: Expr,
        end: Option<Expr>,
        step: Option<Expr>,
    },
    Inclusive {
        start: Expr,
        end: Expr,
        step: Option<Expr>,
    },
}

pub enum Stmt {
    Block(Vec<Stmt>), // "{" Stmt+ "}"
    Struct {
        name: String,
        params: Vec<VarDecl>,
    },
    Expression(Expr),
    Function(FunDecl),
    If(Vec<(Expr, Vec<Stmt>)>, Option<Vec<Stmt>>),
    Return(Option<Expr>),
    Variable(VarDecl, Option<Expr>),
    While {
        condition: Expr,
        body: Vec<Stmt>,
    },
    For {
        var: VarDecl,
        range: Range,
        body: Vec<Stmt>,
    },
}
