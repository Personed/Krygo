use crate::Pos;

#[derive(Debug, Clone)]
pub struct Name {
    pub at: Pos,
    pub text: String,
}
pub type Fields = Vec<(Name, Name)>;
pub type Block = Vec<Stmt>;

#[derive(Default)]
pub struct Module {
    pub records: Vec<(Name, Fields)>,
    pub functions: Vec<Function>,
    pub tests: Vec<(Name, Block)>,
}

pub struct Function {
    pub name: Name,
    pub params: Fields,
    pub result: Option<Name>,
    pub effects: Vec<Name>,
    pub body: Block,
}

pub enum Stmt {
    Bind {
        mutable: bool,
        name: Name,
        annotation: Option<Name>,
        value: Expr,
    },
    Assign(Name, Expr),
    Return(Pos, Expr),
    If(Expr, Block, Block),
    While(Expr, Block),
    For(Name, Expr, Expr, Block),
    Do(Expr),
}

impl Stmt {
    pub fn pos(&self) -> Pos {
        match self {
            Self::Bind { name, .. } | Self::Assign(name, _) | Self::For(name, ..) => name.at,
            Self::Return(at, _) => *at,
            Self::If(expr, ..) | Self::While(expr, ..) | Self::Do(expr) => expr.at,
        }
    }
}

pub struct Expr {
    pub at: Pos,
    pub kind: Kind,
}
pub enum Kind {
    Int(i64),
    Float(f64),
    Bool(bool),
    Text(String),
    Var(Name),
    Field(Box<Expr>, Name),
    Call(Name, Vec<(Option<Name>, Expr)>),
    Unary(String, Box<Expr>),
    Binary(Box<Expr>, String, Box<Expr>),
}
