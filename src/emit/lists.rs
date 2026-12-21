//! Replace a non-escaping append-only list with its last value. Validate
//! every use before rewriting any of them. The empty state is still None.
use crate::ir::*;

pub(super) fn binding(e: &Expr, name: &str) -> bool {
    matches!(&e.kind, Kind::Var(n) if n == name)
}

// len(xs) - 1 is -1 for an empty list, hence the same None as last().
// Both occurrences must be reads of the same binding, never calls.
pub(super) fn last(args: &[Expr]) -> bool {
    let (Kind::Var(name), Kind::Binary(a, op, b)) = (&args[0].kind, &args[1].kind) else {
        return false;
    };
    matches!(args[0].ty, Ty::List(_) | Ty::Array(..))
        && op == "-"
        && matches!(b.kind, Kind::Int(1))
        && matches!(&a.kind, Kind::Op(Op::Len, xs) if binding(&xs[0], name))
}

// Small accessors are an abstraction boundary, not an escape. Only inline
// one pure read with an integer literal as its eager default.
fn accessor(f: &Function) -> Option<(String, i64)> {
    let [(name, _)] = f.sig.params.as_slice() else {
        return None;
    };
    let [Stmt::Return(ret)] = f.body.as_slice() else {
        return None;
    };
    let Kind::Op(Op::UnwrapOr, args) = &ret.kind else {
        return None;
    };
    let (Kind::Op(Op::Get, get), Kind::Int(default)) = (&args[0].kind, &args[1].kind) else {
        return None;
    };
    (f.sig.generics.is_empty() && f.sig.effects.is_empty() && last(get) && binding(&get[0], name))
        .then(|| (f.sig.name.clone(), *default))
}

struct Tail<'a> {
    name: &'a str,
    accessors: &'a [(String, i64)],
    apply: bool,
}

impl Tail<'_> {
    fn expr(&self, e: &mut Expr) -> bool {
        match &mut e.kind {
            Kind::Var(n) => n != self.name,
            Kind::Int(_) | Kind::Float(_) | Kind::Bool(_) | Kind::Text(_) => true,
            Kind::Binary(a, _, b) => self.expr(a) && self.expr(b),
            Kind::Unary(_, v) | Kind::Try(v) => self.expr(v),
            Kind::Op(Op::Get, args) if last(args) && binding(&args[0], self.name) => {
                if self.apply {
                    e.kind = Kind::Var(self.name.into());
                }
                true
            }
            Kind::Call(n, _, args) if args.len() == 1 && binding(&args[0], self.name) => {
                let Some((_, default)) = self.accessors.iter().find(|(key, _)| key == n) else {
                    return false;
                };
                if self.apply {
                    let at = e.at;
                    let input = Expr {
                        at,
                        ty: Ty::option(Ty::Int),
                        kind: Kind::Var(self.name.into()),
                    };
                    let fallback = Expr {
                        at,
                        ty: Ty::Int,
                        kind: Kind::Int(*default),
                    };
                    e.kind = Kind::Op(Op::UnwrapOr, vec![input, fallback]);
                }
                true
            }
            Kind::Call(_, _, args) | Kind::Op(_, args) => args.iter_mut().all(|x| self.expr(x)),
            // This includes match arms with additional bindings or writes.
            _ => false,
        }
    }

    fn block(&self, rest: &mut [Stmt]) -> bool {
        rest.iter_mut().all(|stmt| match stmt {
            Stmt::Set(n, rhs) if n == self.name => {
                let Kind::Op(Op::Push, args) = &mut rhs.kind else {
                    return false;
                };
                if !binding(&args[0], self.name) || !self.expr(&mut args[1]) {
                    return false;
                }
                if self.apply {
                    let item = args.pop().unwrap();
                    rhs.kind = Kind::Variant("Some".into(), vec![item]);
                    rhs.ty = Ty::option(Ty::Int);
                }
                true
            }
            Stmt::Let(n, _, rhs) => n != self.name && self.expr(rhs),
            Stmt::Set(_, rhs) | Stmt::Eval(rhs) | Stmt::Return(rhs) => self.expr(rhs),
            Stmt::If(cond, a, b) => self.expr(cond) && self.block(a) && self.block(b),
            Stmt::While(cond, b) => self.expr(cond) && self.block(b),
            Stmt::For(n, start, end, b) => {
                n != self.name
                    && self.expr(start)
                    && end.as_mut().map_or(true, |e| self.expr(e))
                    && self.block(b)
            }
        })
    }
}

pub(super) fn optimize(program: &mut Program) {
    let accessors: Vec<_> = program.functions.iter().filter_map(accessor).collect();
    for f in &mut program.functions {
        // Bound the analysis work even on generated functions with many
        // local collections. Additional lists keep the ordinary Vec lowering.
        let mut budget = 8;
        for i in 0..f.body.len() {
            let (stmt, rest) = f.body[i..].split_first_mut().unwrap();
            if let Stmt::Let(name, true, init) = stmt {
                if !matches!(&init.ty, Ty::List(t) if **t == Ty::Int)
                    || !matches!(&init.kind, Kind::Items(xs) if xs.is_empty())
                {
                    continue;
                }
                let mut candidate = Tail {
                    name,
                    accessors: &accessors,
                    apply: false,
                };
                if candidate.block(rest) {
                    candidate.apply = true;
                    candidate.block(rest);
                    init.ty = Ty::option(Ty::Int);
                    init.kind = Kind::Variant("None".into(), vec![]);
                }
                budget -= 1;
                if budget == 0 {
                    break;
                }
            }
        }
    }
}

// A numeric expression cannot change any other bindings. Exclude calls,
// control flow and references to the growing list itself. In particular a
// question mark must propagate from the original function, not a closure.
pub(super) fn arithmetic(e: &Expr) -> bool {
    e.ty == Ty::Int
        && match &e.kind {
            Kind::Int(_) | Kind::Var(_) => true,
            Kind::Binary(a, _, b) => arithmetic(a) && arithmetic(b),
            Kind::Unary(_, v) => arithmetic(v),
            _ => false,
        }
}

// A loop normally iterates a snapshot. A list of records can instead
// lend its elements when no branch, including a match arm, can replace
// the owner. Values escaping the loop still use the ordinary clone.
pub(super) fn borrowed_iteration(source: &Expr, body: &Block) -> Option<String> {
    fn stable(e: &Expr, owner: &str) -> bool {
        let safe = |x: &Expr| stable(x, owner);
        match &e.kind {
            Kind::Int(_) | Kind::Bool(_) | Kind::Float(_) | Kind::Text(_) | Kind::Var(_) => true,
            Kind::Field(v, _) | Kind::Try(v) | Kind::Unary(_, v) => safe(v),
            Kind::Binary(a, _, b) => safe(a) && safe(b),
            Kind::Record(fields) => fields.iter().all(|(_, v)| safe(v)),
            Kind::Op(_, args)
            | Kind::Variant(_, args)
            | Kind::Call(_, _, args)
            | Kind::Items(args) => args.iter().all(safe),
            Kind::Match(input, arms) => {
                safe(input)
                    && arms.iter().all(|arm| match &arm.body {
                        ArmBody::Value(v) => safe(v),
                        ArmBody::Block(b, _) => unchanged(b, owner),
                    })
            }
            _ => false,
        }
    }
    fn unchanged(body: &Block, owner: &str) -> bool {
        body.iter().all(|s| match s {
            Stmt::Let(name, _, rhs) | Stmt::Set(name, rhs) => name != owner && stable(rhs, owner),
            Stmt::Return(v) | Stmt::Eval(v) => stable(v, owner),
            Stmt::If(c, a, b) => stable(c, owner) && unchanged(a, owner) && unchanged(b, owner),
            Stmt::For(n, start, None, b) => {
                n != owner && stable(start, owner) && unchanged(b, owner)
            }
            _ => false,
        })
    }
    if !matches!(&source.ty, Ty::List(t) if matches!(**t, Ty::Named(..))) {
        return None;
    }
    let mut base = source;
    while let Kind::Field(parent, _) = &base.kind {
        base = parent;
    }
    let Kind::Var(owner) = &base.kind else {
        return None;
    };
    unchanged(body, owner).then(|| format!("({}).iter()", super::place(source)))
}

pub(super) fn append(body: &Block) -> Option<(&str, &Expr)> {
    let [Stmt::Set(name, v)] = body.as_slice() else {
        return None;
    };
    let Kind::Op(Op::Push, args) = &v.kind else {
        return None;
    };
    (binding(&args[0], name) && arithmetic(&args[1])).then_some((name, &args[1]))
}

// Borrow a record read through an index while its owners stay unchanged.
// A return needs an owned result. Restrict the proof to short tails
// where all reads and writes are known.
pub(super) fn record_ref(v: &Expr, rest: &[Stmt]) -> Option<String> {
    if !matches!(v.ty, Ty::Named(..)) {
        return None;
    }
    let Kind::Op(Op::UnwrapOr, args) = &v.kind else {
        return None;
    };
    let (Kind::Op(Op::Get, get), Kind::Var(fallback)) = (&args[0].kind, &args[1].kind) else {
        return None;
    };
    let Kind::Var(owner) = &get[0].kind else {
        return None;
    };
    if get[0].ty.item().is_none() || rest.len() > 12 {
        return None;
    }
    if !read_only(rest, owner, fallback) {
        return None;
    }
    Some(format!(
        "sequence_ref(&v_{owner},{}).unwrap_or(&v_{fallback})",
        super::expr(&get[1])
    ))
}

// A freshly owned record can move into its destination even when later
// reads still need it. Reborrow the slot on success and the original
// item on failure. Nothing in the remaining block can mutate either.
pub(super) fn move_record(stmts: &[Stmt], index: usize, owner: &str, rhs: &Expr) -> Option<String> {
    let Kind::Op(Op::UnwrapOr, args) = &rhs.kind else {
        return None;
    };
    let Kind::Op(Op::Set, set) = &args[0].kind else {
        return None;
    };
    let Stmt::Let(item, false, value) = stmts.get(index.checked_sub(1)?)? else {
        return None;
    };
    let rest = &stmts[index + 1..];
    if !matches!(value.ty, Ty::Named(..))
        || !matches!(value.kind, Kind::Call(..) | Kind::Record(..))
        || !binding(&args[1], owner)
        || !binding(&set[0], owner)
        || !binding(&set[2], item)
        || rest.len() > 12
        || !read_only(rest, owner, item)
    {
        return None;
    }
    Some(format!(
        "let v_{item} = if let Some(i) = usize::try_from({}).ok().filter(|&i| i<v_{owner}.len()) {{
        v_{owner}[i]=v_{item}; &v_{owner}[i]
    }} else {{ &v_{item} }};",
        super::expr(&set[1])
    ))
}

fn read_only(rest: &[Stmt], owner: &str, item: &str) -> bool {
    fn value(e: &Expr) -> bool {
        match &e.kind {
            Kind::Int(_) | Kind::Bool(_) | Kind::Var(_) | Kind::Text(_) | Kind::Float(_) => true,
            Kind::Field(a, _) | Kind::Unary(_, a) => value(a),
            Kind::Binary(a, _, b) => value(a) && value(b),
            Kind::Op(_, args) | Kind::Call(_, _, args) => args.iter().all(value),
            _ => false,
        }
    }
    rest.iter().all(|stmt| match stmt {
        Stmt::Set(n, rhs) | Stmt::Let(n, _, rhs) => n != owner && n != item && value(rhs),
        Stmt::If(cond, a, b) => {
            value(cond) && read_only(a, owner, item) && read_only(b, owner, item)
        }
        _ => false,
    })
}
