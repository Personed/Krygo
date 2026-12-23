//! Checked, backend-independent intermediate representation. Type parameters
//! survive this phase and can be instantiated by the Rust backend. Direct targets check their accepted subset after validation.
use crate::Pos;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Ty {
    Int,
    Float,
    Bool,
    Text,
    Unit,
    Param(Generic),
    List(Box<Ty>),
    Array(Box<Ty>, usize),
    Map(Box<Ty>, Box<Ty>),
    Named(String, Vec<Ty>),
}
impl fmt::Display for Ty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Int => write!(f, "Int"),
            Self::Float => write!(f, "Float"),
            Self::Bool => write!(f, "Bool"),
            Self::Text => write!(f, "String"),
            Self::Unit => write!(f, "Unit"),
            Self::Param(n) => f.write_str(&n.name),
            Self::List(t) => write!(f, "List<{t}>"),
            Self::Array(t, n) => write!(f, "Array<{t}, {n}>"),
            Self::Map(k, v) => write!(f, "Map<{k}, {v}>"),
            Self::Named(n, args) => {
                f.write_str(n)?;
                if !args.is_empty() {
                    write!(
                        f,
                        "<{}>",
                        args.iter()
                            .map(ToString::to_string)
                            .collect::<Vec<_>>()
                            .join(", ")
                    )?;
                }
                Ok(())
            }
        }
    }
}
impl Ty {
    pub fn option(t: Ty) -> Self {
        Self::Named("Option".into(), vec![t])
    }
    pub fn result(t: Ty, e: Ty) -> Self {
        Self::Named("Result".into(), vec![t, e])
    }
    pub fn scalar(&self) -> bool {
        matches!(self, Self::Int | Self::Float | Self::Bool | Self::Text)
    }
    pub fn item(&self) -> Option<&Ty> {
        match self {
            Self::Array(t, _) | Self::List(t) => Some(t),
            _ => None,
        }
    }
    pub fn as_named(&self, name: &str) -> Option<&[Ty]> {
        match self {
            Self::Named(n, args) if n == name => Some(args),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Generic {
    pub name: String,
    pub key: bool,
}
impl From<&str> for Generic {
    fn from(name: &str) -> Self {
        Self {
            name: name.into(),
            key: false,
        }
    }
}
pub struct Program {
    pub types: Vec<Data>,
    pub functions: Vec<Function>,
    pub tests: Vec<(String, Block)>,
}
#[derive(Clone, PartialEq, Eq)]
pub struct Data {
    pub name: String,
    pub params: Vec<Generic>,
    pub shape: Shape,
}
#[derive(Clone, PartialEq, Eq)]
pub enum Shape {
    Opaque,
    Record(Vec<(String, Ty)>),
    Enum(Vec<(String, Vec<Ty>)>),
}
#[derive(Clone, PartialEq, Eq)]
pub struct Signature {
    pub name: String,
    pub generics: Vec<Generic>,
    pub params: Vec<(String, Ty)>,
    pub result: Ty,
    pub effects: Vec<Effect>,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    Console,
    Clock,
    Env,
    FileRead,
    FileWrite,
    Network,
    Listen,
    Foreign,
}
impl Effect {
    pub fn name(self) -> &'static str {
        match self {
            Self::Console => "Console",
            Self::Clock => "Clock",
            Self::Env => "Env",
            Self::FileRead => "FileRead",
            Self::FileWrite => "FileWrite",
            Self::Network => "Network",
            Self::Listen => "Listen",
            Self::Foreign => "Foreign",
        }
    }
}
#[derive(Clone)]
pub struct Function {
    pub at: Pos,
    pub exported: bool,
    pub foreign: Option<String>,
    pub sig: Signature,
    pub body: Block,
}
pub type Block = Vec<Stmt>;
#[derive(Clone)]
pub enum Stmt {
    Let(String, bool, Expr),
    Set(String, Expr),
    Return(Expr),
    If(Expr, Block, Block),
    While(Expr, Block),
    For(String, Expr, Option<Expr>, Block),
    Eval(Expr),
}
#[derive(Clone)]
pub struct Expr {
    pub at: Pos,
    pub ty: Ty,
    pub kind: Kind,
}
#[derive(Clone)]
pub enum BatchMode {
    All,
    TryMap,
    Until,
    Timeout(Box<Expr>),
}
#[derive(Clone)]
pub enum Kind {
    Int(i64),
    Float(f64),
    Bool(bool),
    Text(String),
    Var(String),
    Field(Box<Expr>, String),
    Join(Vec<Expr>),
    Call(String, Vec<Ty>, Vec<Expr>),
    Spawn(String, Vec<Ty>, Vec<Expr>),
    ParallelMap(Box<Expr>, String),
    Batch(Box<Expr>, Box<Expr>, String, BatchMode),
    Serve(Box<Expr>, Box<Expr>, String, &'static str, bool),
    Record(Vec<(String, Expr)>),
    Variant(String, Vec<Expr>),
    Op(Op, Vec<Expr>),
    Unary(String, Box<Expr>),
    Binary(Box<Expr>, String, Box<Expr>),
    Items(Vec<Expr>),
    Repeat(Box<Expr>, usize),
    Map(Vec<(Expr, Expr)>),
    Match(Box<Expr>, Vec<Arm>),
    Try(Box<Expr>),
}
#[derive(Clone, Copy)]
pub enum Op {
    Standard(&'static str),
    Print,
    Input,
    Clock,
    Len,
    Str,
    Assert,
    AssertEq,
    Get,
    Set,
    Push,
    Put,
    Remove,
    Contains,
    Keys,
    Values,
    UnwrapOr,
    IsSome,
    IsOk,
    ParseInt,
    Trim,
    Split,
}
#[derive(Clone)]
pub struct Arm {
    pub pattern: Pattern,
    pub body: ArmBody,
}
#[derive(Clone)]
pub enum Pattern {
    Wildcard,
    Bool(bool),
    Variant(String, Vec<String>),
}
#[derive(Clone)]
pub enum ArmBody {
    Value(Expr),
    Block(Block, bool),
}
impl Expr {
    pub fn returns(&self) -> bool {
        matches!(&self.kind,Kind::Match(_,arms) if arms.iter().all(|arm|matches!(arm.body,ArmBody::Block(_,true))))
    }
}

// A single assignment of the form x = x +/- constant has no observable
// effects besides the checked update. Leave all other branches intact.
pub(crate) fn adjustment(block: &Block) -> Option<(&str, i64)> {
    let [Stmt::Set(dst, value)] = block.as_slice() else {
        return None;
    };
    let Kind::Binary(left, op, right) = &value.kind else {
        return None;
    };
    let (Kind::Var(src), Kind::Int(n)) = (&left.kind, &right.kind) else {
        return None;
    };
    if src != dst {
        return None;
    }
    match op.as_str() {
        "+" => Some((dst, *n)),
        "-" => Some((dst, n.checked_neg()?)),
        _ => None,
    }
}

// Both backends can reuse a map search for a read-modify-write on the
// same binding. Restrict keys to identical literals and variables. Calls,
// even with identical spelling, may yield different keys or have effects.
pub(crate) fn map_update<'a>(
    name: &str,
    args: &'a [Expr],
) -> Option<(&'a Expr, &'a str, &'a Expr)> {
    let Kind::Binary(left, op, right) = &args[2].kind else {
        return None;
    };
    if args[2].ty != Ty::Int {
        return None;
    }
    let Kind::Op(Op::UnwrapOr, lookup) = &left.kind else {
        return None;
    };
    let Kind::Op(Op::Get, index) = &lookup[0].kind else {
        return None;
    };
    if !matches!(&index[0].kind,Kind::Var(n) if n==name) || !same_key(&args[1], &index[1]) {
        return None;
    }

    Some((&lookup[1], op, right))
}

fn same_key(a: &Expr, b: &Expr) -> bool {
    match (&a.kind, &b.kind) {
        (Kind::Var(x), Kind::Var(y)) | (Kind::Text(x), Kind::Text(y)) => x == y,
        (Kind::Int(x), Kind::Int(y)) => x == y,
        (Kind::Bool(x), Kind::Bool(y)) => x == y,
        _ => false,
    }
}
