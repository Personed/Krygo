use crate::Pos;

#[derive(Debug, Clone)]
pub struct Name {
    pub at: Pos,
    pub text: String,
}
#[derive(Debug)]
pub struct Spec {
    pub name: Name,
    pub args: Vec<Spec>,
    pub size: Option<usize>,
}
pub type Fields = Vec<(Name, Spec)>;
pub type Block = Vec<Stmt>;
pub type Args = Vec<(Option<Name>, Expr)>;

#[derive(Default)]
pub struct Module {
    pub data: Vec<Data>,
    pub functions: Vec<Function>,
    pub tests: Vec<(Name, Block)>,
    pub imports: Vec<Import>,
    pub exports: Vec<Name>,
}

pub struct Import {
    pub path: Name,
    pub alias: Option<Name>,
}

pub struct Generic {
    pub name: Name,
    pub key: bool,
}

pub struct Data {
    pub name: Name,
    pub params: Vec<Generic>,
    pub body: Definition,
}

pub enum Definition {
    Record(Fields),
    Enum(Vec<(Name, Vec<Spec>)>),
}

pub struct Function {
    pub exported: bool,
    pub foreign: Option<String>,
    pub name: Name,
    pub generics: Vec<Generic>,
    pub params: Fields,
    pub result: Option<Spec>,
    pub effects: Vec<Name>,
    pub body: Block,
}

pub enum Stmt {
    Bind {
        mutable: bool,
        name: Name,
        annotation: Option<Spec>,
        value: Expr,
    },
    Assign(Name, Expr),
    Return(Pos, Expr),
    If(Expr, Block, Block),
    While(Expr, Block),
    For(Name, Expr, Option<Expr>, Block),
    Do(Expr),
}
impl Stmt {
    pub fn pos(&self) -> Pos {
        match self {
            Self::Bind { name, .. } | Self::Assign(name, _) | Self::For(name, ..) => name.at,
            Self::Return(at, _) => *at,
            Self::If(e, ..) | Self::While(e, ..) | Self::Do(e) => e.at,
        }
    }
}

pub struct Expr {
    pub height: usize,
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
    Call(Name, Vec<Spec>, Args),
    Unary(String, Box<Expr>),
    Binary(Box<Expr>, String, Box<Expr>),
    Items(Vec<Expr>, Option<usize>),
    Map(Vec<(Expr, Expr)>),
    Index(Box<Expr>, Box<Expr>),
    Match(Box<Expr>, Vec<Arm>),
    Try(Box<Expr>),
}
pub struct Arm {
    pub tag: Name,
    pub bindings: Vec<Name>,
    pub body: ArmBody,
}
pub enum ArmBody {
    Value(Expr),
    Block(Block),
}

// Prefix nesting and postfix chains can combine into a deeper tree than
// either parser counter. Guard the actual expression before semantic passes.
impl Expr {
    pub fn new(at: Pos, kind: Kind) -> crate::Result<Self> {
        let height = 1 + match &kind {
            Kind::Try(v) | Kind::Unary(_, v) | Kind::Field(v, _) => v.height,
            Kind::Index(a, b) | Kind::Binary(a, _, b) => a.height.max(b.height),
            Kind::Map(pairs) => pairs
                .iter()
                .map(|(k, v)| k.height.max(v.height))
                .max()
                .unwrap_or(0),
            Kind::Items(v, _) => v.iter().map(|v| v.height).max().unwrap_or(0),
            Kind::Call(_, _, args) => args.iter().map(|(_, v)| v.height).max().unwrap_or(0),
            Kind::Match(v, arms) => arms
                .iter()
                .filter_map(|a| match &a.body {
                    ArmBody::Value(e) => Some(e.height),
                    ArmBody::Block(_) => None,
                })
                .fold(v.height, usize::max),
            _ => 0,
        };
        if height > 64 {
            return Err(at.error("E013", "split this expression into smaller bindings"));
        }
        Ok(Self { at, kind, height })
    }
}
