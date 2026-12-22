//! Rust bootstrap backend. Only checked IR crosses this boundary.
use crate::{ir::*, Target};
use std::fmt::Write;
mod fusion;
mod lists;
pub(crate) mod probes;
mod ranges;
use probes::Probes;

fn ty(t: &Ty) -> String {
    match t {
        Ty::Int => "i64".into(),
        Ty::Float => "f64".into(),
        Ty::Text => "String".into(),
        Ty::Bool => "bool".into(),
        Ty::Unit => "()".into(),
        Ty::Param(n) => format!("G_{}", n.name),
        Ty::Array(t, n) => format!("[{};{n}]", ty(t)),
        Ty::List(t) => format!("Vec::<{}>", ty(t)),
        Ty::Map(k, v) => format!("std::collections::BTreeMap::<{},{}>", ty(k), ty(v)),
        Ty::Named(n, ts) => format!("{}{}", type_name(n), arguments(ts)),
    }
}
fn type_name(n: &str) -> String {
    match n {
        "Option" | "Result" => n.into(),
        _ => format!("Data_{n}"),
    }
}
fn arguments(ts: &[Ty]) -> String {
    if ts.is_empty() {
        String::new()
    } else {
        format!("::<{}>", ts.iter().map(ty).collect::<Vec<_>>().join(","))
    }
}
fn parameters(ts: &[Generic], bounded: bool) -> String {
    let bounds = if bounded {
        ":Clone+PartialEq+std::fmt::Debug+Send+Sync+'static"
    } else {
        ""
    };
    if ts.is_empty() {
        String::new()
    } else {
        format!(
            "<{}>",
            ts.iter()
                .map(|s| {
                    let ord = match (s.key, bounded) {
                        (true, true) => "+Ord",
                        (true, false) => ":Ord",
                        _ => "",
                    };
                    format!("G_{}{bounds}{ord}", s.name)
                })
                .collect::<Vec<_>>()
                .join(",")
        )
    }
}
fn tag(t: &Ty, variant: &str, pattern: bool) -> String {
    let Ty::Named(name, _) = t else {
        unreachable!()
    };
    let prefix = if pattern { type_name(name) } else { ty(t) };
    match name.as_str() {
        "Option" | "Result" => format!("{prefix}::{variant}"),
        _ => format!("{prefix}::Case_{variant}"),
    }
}
fn tuple(values: &[String]) -> String {
    if values.is_empty() {
        String::new()
    } else {
        format!("({})", values.join(", "))
    }
}
fn values(items: &[Expr]) -> Vec<String> {
    items.iter().map(expr).collect()
}

// Borrow variable/field paths while inspecting a collection. An expression
// that produces an owned temporary still executes exactly once.
fn place(e: &Expr) -> String {
    match &e.kind {
        Kind::Var(n) => format!("v_{n}"),
        Kind::Field(base, n) => format!("({}).field_{n}", place(base)),
        _ => expr(e),
    }
}

// A borrowed literal needs neither a String allocation nor a clone.
fn borrow(e: &Expr) -> String {
    match &e.kind {
        Kind::Text(text) => format!("{text:?}"),
        Kind::Op(Op::UnwrapOr, args)
            if e.ty == Ty::Text && matches!(args[1].kind, Kind::Text(_) | Kind::Var(_)) =>
        {
            if let Kind::Op(Op::Get, get) = &args[0].kind {
                if get[0].ty.item().is_some() {
                    return format!(
                        "sequence_ref(&({}),{}).map(String::as_str).unwrap_or({})",
                        place(&get[0]),
                        expr(&get[1]),
                        borrow(&args[1])
                    );
                }
            }
            format!("&*({})", expr(e))
        }
        _ if e.ty == Ty::Text => format!("&*({})", place(e)),
        _ => format!("&({})", place(e)),
    }
}

// Parameters are immutable. Pass concrete text, records and collections by
// reference, but clone at value uses (returning or saving an input).
// Generic functions retain their value ABI even when instantiated with
// a collection. The checker records all inferred type arguments on calls.
fn shared_parameter(t: &Ty, generic: bool) -> &'static str {
    if !generic && matches!(t, Ty::Text | Ty::List(_) | Ty::Map(..) | Ty::Named(..)) {
        "&"
    } else {
        ""
    }
}

// Workers own their input. Borrow only inside the worker after transfer.
fn worker(items: &Expr, name: &str) -> String {
    let prefix = shared_parameter(items.ty.item().expect("checked worker input"), false);
    format!("|ctx,item|function_{name}(ctx,{prefix}item)")
}

// A returned constructor can take ownership of a same-block local if
// the entire return reads it just once. Count uses even in operands that
// borrow the value. On unrecognised control flow retain ordinary copies.
fn returned(e: &Expr, previous: &[Stmt], owned: &[String]) -> String {
    fn reads<'a>(e: &'a Expr, names: &mut Vec<&'a str>) -> bool {
        match &e.kind {
            Kind::Var(name) => {
                names.push(name);
                true
            }
            Kind::Bool(_) | Kind::Float(_) | Kind::Int(_) | Kind::Text(_) => true,
            Kind::Field(base, _) | Kind::Unary(_, base) | Kind::Try(base) => reads(base, names),
            Kind::Binary(a, _, b) => reads(a, names) && reads(b, names),
            Kind::Record(fields) => fields.iter().all(|(_, v)| reads(v, names)),
            Kind::Variant(_, args) | Kind::Op(_, args) | Kind::Call(_, _, args) => {
                args.iter().all(|v| reads(v, names))
            }
            Kind::Match(subject, arms) => {
                reads(subject, names)
                    && arms.iter().all(|arm| match &arm.body {
                        ArmBody::Value(v) => reads(v, names),
                        ArmBody::Block(..) => false,
                    })
            }
            _ => false,
        }
    }
    if !matches!(
        e.kind,
        Kind::Var(_)
            | Kind::Record(_)
            | Kind::Variant(..)
            | Kind::Op(Op::Push | Op::Put | Op::Values, _)
            | Kind::Match(..)
    ) {
        return expr(e);
    }
    let mut names = Vec::new();
    if !reads(e, &mut names) {
        return expr(e);
    }
    names.sort_unstable();
    let mut moves = Vec::new();
    let locals = previous.iter().filter_map(|s| match s {
        Stmt::Let(n, ..) => Some(n),
        _ => None,
    });
    for n in owned.iter().chain(locals) {
        let i = names.partition_point(|&x| x < n.as_str());
        if names.get(i) == Some(&n.as_str()) && names.get(i + 1) != Some(&n.as_str()) {
            moves.push(n.as_str());
        }
    }
    value(e, &moves)
}

fn expr(e: &Expr) -> String {
    value(e, &[])
}

fn value(e: &Expr, moves: &[&str]) -> String {
    let loc = format!("{}, {}", e.at.line, e.at.column);
    match &e.kind {
        Kind::Int(n) => format!("({n}i64)"),
        Kind::Float(n) => format!("({n:?}f64)"),
        Kind::Bool(b) => b.to_string(),
        Kind::Text(s) => format!("String::from({s:?})"),
        // A fused split column is a slice. String::from moves owned
        // strings and materializes borrowed columns only on escape.
        Kind::Var(n) if moves.contains(&n.as_str()) && e.ty == Ty::Text => {
            format!("String::from(v_{n})")
        }
        Kind::Var(n) if moves.contains(&n.as_str()) => place(e),
        Kind::Var(_) if e.ty == Ty::Text => format!("({}).to_owned()", place(e)),
        Kind::Var(_) | Kind::Field(..) => format!("({}).clone()", place(e)),
        Kind::Join(parts) => format!(
            "format!({:?}, {})",
            "{}".repeat(parts.len()),
            values(parts).join(", ")
        ),
        Kind::Call(n, ts, args)
            if ts.is_empty()
                && matches!(
                    args.as_slice(),
                    [Expr {
                        kind: Kind::Op(Op::Input, _),
                        ..
                    }]
                ) =>
        {
            format!(
                "{{rt.site((),{},{});rt.with_input(|line|function_{n}(rt,line))}}",
                args[0].at.line, args[0].at.column
            )
        }
        Kind::Call(n, ts, args) => {
            let mut inputs = vec!["rt".to_string()];
            inputs.extend(args.iter().map(|arg| {
                if shared_parameter(&arg.ty, !ts.is_empty()).is_empty() {
                    expr(arg)
                } else {
                    borrow(arg)
                }
            }));
            format!("function_{n}{}({})", arguments(ts), inputs.join(", "))
        }
        Kind::Spawn(n, ts, args) => {
            // Evaluate all operands on the parent, once, before moving the captures.
            let mut code = String::from("{");
            let mut params = vec!["worker".to_owned()];
            for (i, arg) in args.iter().enumerate() {
                write!(code, "let capture_{i}={};", expr(arg)).unwrap();
                let prefix = shared_parameter(&arg.ty, !ts.is_empty());
                params.push(format!("{prefix}capture_{i}"));
            }
            write!(
                code,
                "spawn_task(move |worker|function_{n}{}({}))}}",
                arguments(ts),
                params.join(",")
            )
            .unwrap();
            code
        }
        Kind::ParallelMap(items, n) => {
            format!("parallel_map({},{})", expr(items), worker(items, n))
        }
        Kind::Batch(items, limit, n, mode) => {
            let op = match mode {
                BatchMode::All => "batch",
                BatchMode::TryMap => "try_map",
                BatchMode::Until => "batch_until",
                BatchMode::Timeout(ms) => {
                    return format!(
                        "rt.task_batch_timeout({},{},rt.site({},{loc}),{})",
                        expr(items),
                        expr(limit),
                        expr(ms),
                        worker(items, n)
                    )
                }
            };
            format!(
                "rt.task_{op}({},rt.site({},{loc}),{})",
                expr(items),
                expr(limit),
                worker(items, n)
            )
        }
        Kind::Serve(addr, count, n, mode, control) => {
            let f = if *mode == "Stream" {
                format!("|ctx,req,i|function_{n}(ctx,req,i)")
            } else {
                format!("|ctx,req|function_{n}(ctx,req).into()")
            };
            format!(
                "rt.serve({},rt.site({},{loc}),Handler::{mode}({f}),{control})",
                expr(addr),
                expr(count)
            )
        }
        Kind::Record(fields) => {
            let pairs = fields
                .iter()
                .map(|(n, v)| format!("field_{n}: {}", value(v, moves)))
                .collect::<Vec<_>>();
            format!("({} {{ {} }})", ty(&e.ty), pairs.join(", "))
        }
        Kind::Variant(n, args) => {
            let fields = args.iter().map(|v| value(v, moves)).collect::<Vec<_>>();
            format!("{}{}", tag(&e.ty, n, false), tuple(&fields))
        }
        Kind::Op(op, args) => builtin(*op, args, &loc, moves),
        Kind::Unary(op, right) => {
            let r = expr(right);
            if e.ty == Ty::Int {
                format!("integer(({r}).checked_neg(), {loc})")
            } else {
                format!("({op}({r}))")
            }
        }
        Kind::Binary(left, op, right) if e.ty == Ty::Bool && left.ty == Ty::Text => {
            format!("(({}) {op} ({}))", borrow(left), borrow(right))
        }
        Kind::Binary(left, op, right)
            if op == "%"
                && e.ty == Ty::Int
                && matches!(right.kind, Kind::Int(1..=4_294_967_295)) =>
        {
            // A positive literal cannot trap, even for i64::MIN. Never
            // narrow a negative dividend or lose its signed remainder.
            format!("small_rem({}, {})", expr(left), expr(right))
        }
        Kind::Binary(left, op, right) => {
            let l = expr(left);
            let r = expr(right);
            match e.ty {
                Ty::Int => {
                    let method = checked_op(op);
                    format!("integer(({l}).checked_{method}({r}), {loc})")
                }
                Ty::Text => format!("({l} + &({r}))"),
                _ => format!("({l} {op} {r})"),
            }
        }
        Kind::Items(items) => {
            let vs = values(items).join(",");
            match &e.ty {
                Ty::List(_) if items.is_empty() => format!("{}::new()", ty(&e.ty)),
                Ty::List(_) => format!("vec![{vs}]"),
                Ty::Array(..) => format!("{{let seq: {} = [{vs}]; seq}}", ty(&e.ty)),
                _ => unreachable!(),
            }
        }
        Kind::Repeat(item, n) => format!(
            "{{let item={}; std::array::from_fn::<_,{n},_>(|_|item.clone())}}",
            expr(item)
        ),
        Kind::Map(entries) => {
            let mut text = format!("{{let mut table={}::new();", ty(&e.ty));
            for (k, v) in entries {
                write!(text, "table.insert({},{});", expr(k), expr(v)).unwrap();
            }
            text.push_str("table}");
            text
        }
        Kind::Match(subject, arms) => {
            // A tag-only match need not materialize the payload. Otherwise
            // consume a last-use owner or take an independent snapshot.
            let input = if arms.iter().all(|a| match &a.pattern {
                Pattern::Variant(_, names) => names.iter().all(|n| n == "_"),
                _ => true,
            }) {
                place(subject)
            } else {
                value(subject, moves)
            };
            let mut s = format!("(match {input} {{");
            for arm in arms {
                let pat = match &arm.pattern {
                    Pattern::Wildcard => "_".into(),
                    Pattern::Bool(b) => b.to_string(),
                    Pattern::Variant(n, vars) => {
                        let names = vars
                            .iter()
                            .map(|v| {
                                if v == "_" {
                                    "_".into()
                                } else {
                                    format!("v_{v}")
                                }
                            })
                            .collect::<Vec<_>>();
                        format!("{}{}", tag(&subject.ty, n, true), tuple(&names))
                    }
                };
                let rhs = match &arm.body {
                    ArmBody::Value(v) => match &arm.pattern {
                        Pattern::Variant(_, bindings) => returned(v, &[], bindings),
                        _ => expr(v),
                    },
                    ArmBody::Block(b, _) => match &arm.pattern {
                        Pattern::Variant(_, owned) => scoped_block(b, &[], owned),
                        _ => block(b),
                    },
                };
                let mut rhs = rhs;
                if probes::mode() == Some(Probes::Replay) {
                    if let Pattern::Variant(_, names) = &arm.pattern {
                        let mut init = String::new();
                        for n in names.iter().filter(|n| n.as_str() != "_") {
                            write!(init, "dbg_var({n:?},&v_{n},true);").unwrap()
                        }
                        rhs = format!("{{let _arm=dbg_scope();{init}{rhs}}}");
                    }
                }
                writeln!(s, "{pat} => {rhs},").unwrap();
            }
            s.push_str("})");
            s
        }
        Kind::Try(v) => format!("({}?)", expr(v)),
    }
}

fn checked_op(op: &str) -> &'static str {
    match op {
        "+" => "add",
        "-" => "sub",
        "*" => "mul",
        "/" => "div",
        "%" => "rem",
        _ => unreachable!(),
    }
}

fn builtin(op: Op, args: &[Expr], loc: &str, moves: &[&str]) -> String {
    use Op::*;
    let arg = |i: usize| value(&args[i], if matches!(op, Push | Put) { moves } else { &[] });
    let host = || place(&args[0]);
    let key = || {
        if args[1].ty == Ty::Text {
            borrow(&args[1])
        } else {
            format!("&({})", arg(1))
        }
    };
    match op {
        Standard("text_join") if matches!(&args[0].kind, Kind::Items(xs) if !xs.is_empty()) => {
            // A literal list used only by join needs a stack slice of
            // borrowed strings. Keep temporary strings alive through join.
            let Kind::Items(xs) = &args[0].kind else {
                unreachable!()
            };
            let parts = xs.iter().map(borrow).collect::<Vec<_>>().join(",");
            format!("join_strings(&[{parts}],{})", borrow(&args[1]))
        }
        // JSON readers borrow the document. Only the selected value escapes.
        Standard("json_at") => format!("rt.json_at({},{})", borrow(&args[0]), arg(1)),
        // Materialize borrowed text in the runtime's spare reply buffer.
        // Newly computed strings can already move into a reply directly.
        Standard(symbol @ ("http_text" | "http_html" | "http_json"))
            if matches!(args[1].kind, Kind::Text(_) | Kind::Var(_) | Kind::Field(..)) =>
        {
            format!(
                "rt.{symbol}({},rt.reply_buffers.body({}))",
                arg(0),
                borrow(&args[1])
            )
        }
        Standard(symbol)
            if symbol.starts_with("text_")
                || symbol.starts_with("json_")
                || symbol.starts_with("path_")
                || symbol.starts_with("regex_")
                || symbol.starts_with("url_")
                || symbol.starts_with("csv_")
                || symbol == "uuid_parse"
                || symbol.starts_with("encoding_")
                || matches!(symbol, "bytes_length" | "http_route" | "http_bearer") =>
        {
            let inputs = args.iter().map(borrow).collect::<Vec<_>>();
            format!("rt.{symbol}({})", inputs.join(","))
        }
        Standard(symbol @ ("now_ms" | "task_cancelled" | "http_cancelled" | "http_shutdown")) => {
            format!("{{rt.site((),{loc});rt.{symbol}()}}")
        }
        Standard(symbol)
            if symbol.starts_with("fs_")
                || symbol.starts_with("log_")
                || matches!(
                    symbol,
                    "http_get"
                        | "http_post"
                        | "env_get"
                        | "time_sleep_ms"
                        | "bytes_read"
                        | "bytes_write"
                ) =>
        {
            let mut values: Vec<_> = args.iter().map(expr).collect();
            let last = values.last_mut().unwrap();
            *last = format!("rt.site({last},{loc})");
            format!("rt.{symbol}({})", values.join(","))
        }
        Standard(symbol) => format!(
            "rt.{symbol}({})",
            args.iter().map(expr).collect::<Vec<_>>().join(",")
        ),
        Print => format!("rt.output(rt.site(({}).to_string(),{loc}))", host()),
        Str => format!("({}).to_string()", host()),
        Input => format!("{{rt.site((),{loc});rt.input()}}"),
        Clock => format!("{{rt.site((),{loc});rt.now_ms()}}"),
        Assert => format!("check({}, {loc})", arg(0)),
        AssertEq => format!("check_eq({}, {}, {loc})", arg(0), arg(1)),
        Len if args[0].ty == Ty::Text => format!("(({}).chars().count() as i64)", host()),
        Len => format!("(({}).len() as i64)", host()),
        Get if matches!(args[0].ty, Ty::Map(..)) => {
            format!("({}).get({}).cloned()", host(), key())
        }
        Get if lists::last(args) => format!("({}).last().cloned()", host()),
        Get => format!("sequence_get(&({}),{})", host(), arg(1)),
        Set => format!("sequence_set({},{},{})", arg(0), arg(1), arg(2)),
        Push => format!("{{let mut xs={}; xs.push({}); xs}}", arg(0), arg(1)),
        // A snapshot update can discard a whole record tree. Borrow only
        // when both operands are simple reads, never across a mutating arm.
        Put if matches!(args[2].ty, Ty::Named(..) | Ty::List(_) | Ty::Map(..))
            && matches!(args[0].kind, Kind::Var(_) | Kind::Field(..))
            && !matches!(&args[0].kind, Kind::Var(n) if moves.contains(&n.as_str()))
            && matches!(args[1].kind, Kind::Var(_) | Kind::Text(_) | Kind::Int(_))
            && matches!(args[2].kind, Kind::Var(_)) =>
        {
            format!("map_snapshot(&({}),{},{})", host(), arg(1), arg(2))
        }
        Put => format!(
            "{{let mut xs={}; xs.insert({},{}); xs}}",
            arg(0),
            arg(1),
            arg(2)
        ),
        Remove => format!("{{let mut xs={}; xs.remove(&({})); xs}}", arg(0), arg(1)),
        Contains if matches!(args[0].ty, Ty::Map(..)) => {
            format!("({}).contains_key({})", host(), key())
        }
        Contains => format!("({}).contains(&({}))", host(), arg(1)),
        Keys => format!("({}).keys().cloned().collect::<Vec<_>>()", host()),
        Values if matches!(&args[0].kind, Kind::Var(n) if moves.contains(&n.as_str())) => {
            format!("({}).into_values().collect::<Vec<_>>()", host())
        }
        Values => format!("({}).values().cloned().collect::<Vec<_>>()", host()),
        IsSome => format!("({}).is_some()", host()),
        IsOk => format!("({}).is_ok()", host()),
        // Reading a binding or a literal cannot fail or have side effects.
        // Skip the owned copy on success. All other fallbacks stay eager.
        UnwrapOr
            if matches!(args[1].kind, Kind::Var(_) | Kind::Text(_))
                && !matches!(args[1].ty, Ty::Int | Ty::Bool | Ty::Float) =>
        {
            let error = if args[0].ty.as_named("Result").is_some() {
                "_"
            } else {
                ""
            };
            format!("({}).unwrap_or_else(|{error}| {})", arg(0), arg(1))
        }
        UnwrapOr => format!("({}).unwrap_or({})", arg(0), arg(1)),
        ParseInt => format!(
            "({}).parse::<i64>().map_err(|_| String::from(\"invalid integer\"))",
            borrow(&args[0])
        ),
        Trim => format!("({}).trim().to_owned()", host()),
        Split if matches!(&args[0].kind, Kind::Op(Op::Trim, _)) => {
            let Kind::Op(_, input) = &args[0].kind else {
                unreachable!()
            };
            format!(
                "({}).trim().split({}).map(str::to_owned).collect::<Vec<_>>()",
                place(&input[0]),
                borrow(&args[1])
            )
        }
        Split => format!(
            "({}).split({}).map(str::to_owned).collect::<Vec<_>>()",
            host(),
            borrow(&args[1])
        ),
    }
}

// Rebinding a collection to its own update can reuse storage. Evaluate
// arguments before mutation so reads of the original value remain valid.
fn assignment(name: &str, v: &Expr) -> String {
    if let Kind::Op(op, args) = &v.kind {
        // set(xs, i, x).unwrap_or(xs) replaces one element or keeps the
        // original sequence. Evaluate i and x before taking a mutable borrow,
        // even when i is out of bounds. Other fallbacks must still execute.
        if let (Op::UnwrapOr, [update, fallback]) = (op, args.as_slice()) {
            if let Kind::Op(Op::Set, inputs) = &update.kind {
                if matches!((&inputs[0].kind, &fallback.kind), (Kind::Var(src), Kind::Var(alt)) if src == name && alt == name)
                {
                    return format!(
                        "{{let index={}; let item={}; if let Ok(i)=usize::try_from(index) {{ if let Some(slot)=v_{name}.get_mut(i) {{ *slot=item; }} }} }}",
                        expr(&inputs[1]), expr(&inputs[2])
                    );
                }
            }
        }
        if matches!(args.first().map(|a| &a.kind),Some(Kind::Var(n)) if n==name) {
            match op {
                Op::Push => {
                    return format!("{{let item={}; v_{name}.push(item);}}", expr(&args[1]))
                }
                Op::Put => {
                    if let Some((default, op, rhs)) = map_update(name, args) {
                        // Both operands can inspect the old map or propagate an
                        // error. Evaluate them in order before borrowing the slot.
                        let at = args[2].at;
                        return format!(
                            "{{let key={}; let fallback={}; let rhs={}; let slot=v_{name}.entry(key).or_insert(fallback); *slot=integer((*slot).checked_{}(rhs), {}, {});}}",
                            expr(&args[1]), expr(default), expr(rhs), checked_op(op), at.line, at.column
                        );
                    }
                    return format!(
                        "{{let key={}; let item={}; v_{name}.insert(key,item);}}",
                        expr(&args[1]),
                        expr(&args[2])
                    );
                }
                Op::Remove => {
                    return format!("{{let key={}; v_{name}.remove(&key);}}", expr(&args[1]))
                }
                _ => {}
            }
        }
    }
    format!("v_{name} = {};", expr(v))
}
// Select the increment and its original diagnostic site together. A
// nested condition must run only when its own parent branch is taken.
fn selected_adjustment<'a>(
    cond: &Expr,
    yes: &'a Block,
    no: &'a Block,
    depth: u8,
) -> Option<(&'a str, String)> {
    fn arm(stmts: &Block, depth: u8) -> Option<(&str, String)> {
        match stmts.as_slice() {
            [Stmt::Set(_, value)] => {
                let (name, delta) = adjustment(stmts)?;
                Some((
                    name,
                    format!("({delta}i64,{},{})", value.at.line, value.at.column),
                ))
            }
            [Stmt::If(cond, yes, no)] if depth > 0 => selected_adjustment(cond, yes, no, depth - 1),
            _ => None,
        }
    }
    let (name, a) = arm(yes, depth)?;
    let (other, b) = arm(no, depth)?;
    (name == other).then(|| (name, format!("if {} {{ {a} }} else {{ {b} }}", expr(cond))))
}

fn block(stmts: &[Stmt]) -> String {
    scoped_block(stmts, &[], &[])
}

fn scoped_block(stmts: &[Stmt], functions: &[Function], owned: &[String]) -> String {
    if let Some(mode) = probes::mode() {
        return probes::block_with_probes(stmts, mode);
    }
    let mut out = String::from("{\n");
    let mut iter = stmts.iter().enumerate();
    while let Some((index, stmt)) = iter.next() {
        if let Some(code) = fusion::reduce(stmts, index) {
            writeln!(out, "{code}").unwrap();
            iter.nth(2); // the other three statements in the fused pair
            continue;
        }
        match stmt {
            Stmt::Let(n, mutable, v) => {
                let rest = &stmts[index + 1..];
                if let Some(code) = fusion::stream(stmts, index, functions) {
                    writeln!(out, "{code}").unwrap();
                    iter.nth(3); // snapshot, update, accumulator and reduction
                    continue;
                }
                if !mutable {
                    if let Some(code) = fusion::trimmed_join(n, v, rest) {
                        writeln!(out, "return {code};").unwrap();
                        break;
                    }
                    if let Some((count, code)) = fusion::columns(n, v, rest) {
                        writeln!(out, "{code}").unwrap();
                        iter.nth(count - 1);
                        continue;
                    }
                    if let Some(read) = lists::record_ref(v, rest) {
                        writeln!(out, "let v_{n}: &{} = {read};", ty(&v.ty)).unwrap();
                        continue;
                    }
                }
                let prefix = if *mutable { "mut " } else { "" };
                writeln!(out, "let {prefix}v_{n}: {} = {};", ty(&v.ty), expr(v))
            }
            Stmt::Set(n, v) => {
                // Only the direct scope owns its by-value parameters or
                // pattern bindings, never an inner loop or branch.
                if let Kind::Var(src) = &v.kind {
                    if owned.contains(src) && fusion::dead_after(&stmts[index + 1..], src, src) {
                        writeln!(out, "v_{n} = v_{src};").unwrap();
                        continue;
                    }
                }
                // This block owns the fresh record. A final insertion can
                // move it after evaluating the key against the original map.
                if let (Kind::Op(Op::Put, args), [.., Stmt::Let(item, false, init)]) =
                    (&v.kind, &stmts[..index])
                {
                    if index + 1 == stmts.len()
                        && matches!(init.kind, Kind::Record(_))
                        && lists::binding(&args[0], n)
                        && lists::binding(&args[2], item)
                    {
                        writeln!(out, "{{let key={}; v_{n}.insert(key,v_{item});}}", expr(&args[1])).unwrap();
                        continue;
                    }
                }
                let code = lists::move_record(stmts, index, n, v)
                    .unwrap_or_else(|| assignment(n, v));
                writeln!(out, "{code}")
            }
            Stmt::Return(v) => writeln!(out, "return {};", returned(v, &stmts[..index], owned)),
            Stmt::If(cond, a, b) => {
                if let Some((name, choice)) = selected_adjustment(cond, a, b, 3) {
                    writeln!(
                        out,
                        "{{let (delta,line,col)={choice}; v_{name}=integer(v_{name}.checked_add(delta),line,col);}}"
                    )
                } else {
                    writeln!(out, "if {} {} else {}", expr(cond), block(a), block(b))
                }
            }
            Stmt::While(cond, b) => {
                if let Some(code) = index.checked_sub(1)
                    .and_then(|i| fusion::divisors(&stmts[i], cond, b))
                {
                    writeln!(out, "{code}")
                } else {
                    writeln!(out, "while {} {}", expr(cond), block(b))
                }
            }
            Stmt::For(n, first, last, body) => {
                if let Some(code) = index.checked_sub(1)
                    .and_then(|i| fusion::dense(&stmts[i], stmt))
                {
                    writeln!(out, "{code}").unwrap();
                    continue;
                }
                if let Some(code) = last.as_ref().and_then(|end| ranges::guarded(n, first, end, body))
                {
                    writeln!(out, "{code}").unwrap();
                    continue;
                }
                if let (Some(end), Some((dst, item))) = (last, lists::append(body)) {
                    writeln!(
                        out,
                        "append_range({}, {}, &mut v_{dst}, |v_{n}| {});",
                        expr(first), expr(end), expr(item)
                    ).unwrap();
                    continue;
                }
                let iter = match last {
                    Some(end) => format!("({})..({})", expr(first), expr(end)),
                    None if matches!(first.ty, Ty::Map(..)) => {
                        if let Some(code) = fusion::map_fold(n, first, body) {
                            writeln!(out, "{code}").unwrap();
                            continue;
                        }
                        // Snapshot keys only. The loop may replace the map.
                        format!("({}).keys().cloned().collect::<Vec<_>>()", place(first))
                    }
                    None => match &first.kind {
                        Kind::Op(Op::Split, args) => {
                            // Snapshot both operands before the loop. Slices
                            // become owned only when a field escapes.
                            let separator = match args[1].kind {
                                Kind::Text(_) => borrow(&args[1]),
                                _ => format!("&*({})", expr(&args[1])),
                            };
                            format!("({}).split({separator})", expr(&args[0]))
                        }
                        _ => lists::borrowed_iteration(first, body).unwrap_or_else(|| expr(first)),
                    },
                };
                writeln!(out, "for v_{n} in {iter} {}", block(body))
            }
            Stmt::Eval(e) => writeln!(out, "{};", expr(e)),
        }
        .unwrap();
    }
    out.push('}');
    out
}

// Resolve imports across the full project. Startup and replay validation
// still apply to programs that cannot use any of the corresponding grants.
pub(crate) fn runtime_sources(access: &crate::project::Access) -> String {
    let mut out = source!("runtime.rs");
    out.push_str(&source!("trace_results.rs"));
    if access.imports_standard("math") {
        out.push_str(&source!("math.rs"));
    }
    if access.imports_standard("text") {
        out.push_str(&source!("stdlib.rs"));
    }
    out.push_str(&source!("tls.rs"));
    if access.imports_standard("random") || access.imports_standard("uuid") {
        out.push_str(&source!("random.rs"));
    }
    if access.imports_standard("regex") {
        out.push_str(&source!("regex.rs"));
    }
    if access.imports_standard("csv") {
        out.push_str(&source!("csv.rs"));
    }
    if access.imports_standard("url") || access.imports_standard("http") {
        out.push_str(&source!("url.rs"));
    }
    if access.imports_standard("task")
        || access.imports_standard("sync")
        || access.imports_standard("testing")
    {
        out.push_str("const TASK_TRACES: bool = true;\n");
        out.push_str(&source!("tasks.rs"));
    } else {
        // Task<T> can occur in a signature, but constructing a task requires
        // the task module. No scheduling or worker state is reachable.
        out.push_str("const TASK_TRACES: bool = false;\ntype WorkerDeadline = ();\n");
        out.push_str("#[derive(Clone, Debug, PartialEq)] struct Data_Task<T>(std::marker::PhantomData<T>);\n");
    }
    let env = access.imports_standard("env");
    writeln!(out, "const ENV_GRANTS: bool = {env};").unwrap();
    if env || access.imports_standard("time") {
        out.push_str(&source!("standard.rs"));
    }
    if access.imports_standard("path")
        || access.imports_standard("fs")
        || access.imports_standard("bytes")
    {
        out.push_str(&source!("paths.rs"));
    }
    if access.imports_standard("bytes") || access.imports_standard("encoding") {
        out.push_str(&source!("encoding.rs"));
    }
    if access.imports_standard("bytes") {
        out.push_str(&source!("binary.rs"));
    }
    if access.imports_standard("log") {
        out.push_str(&source!("log.rs"));
    }
    if access.imports_standard("json") || access.imports_standard("log") {
        out.push_str(&source!("json.rs"));
    }
    if access.imports_standard("fs") || access.imports_standard("bytes") {
        out.push_str(&source!("files.rs"));
    }
    if access.imports_standard("http") {
        out.push_str("const NETWORK_GRANTS: bool = true;\n");
        out.push_str(&source!("transport.rs"));
        out.push_str(&source!("http.rs"));
        out.push_str(&source!("http_helpers.rs"));
        out.push_str(&source!("server.rs"));
        out.push_str(&source!("pool.rs"));
        out.push_str(&source!("http_metrics.rs"));
    } else {
        out.push_str("const NETWORK_GRANTS: bool = false;\ntype ReplyBuffers = ();\n");
    }
    out
}

// Inline a few levels of small branching recursive functions. This
// preserves every call's arithmetic, order and diagnostics without a
// cache. Bound both the branching factor and static expansion cost.
fn expand_recursion(f: &Function) -> bool {
    fn calls(e: &Expr, name: &str, budget: &mut usize) -> Option<usize> {
        *budget = budget.checked_sub(1)?;
        match &e.kind {
            Kind::Var(_) | Kind::Int(_) | Kind::Bool(_) | Kind::Float(_) => Some(0),
            Kind::Binary(l, _, r) => Some(calls(l, name, budget)? + calls(r, name, budget)?),
            Kind::Unary(_, arg) => calls(arg, name, budget),
            Kind::Call(n, _, args) if n == name => args
                .iter()
                .try_fold(1, |sum, a| Some(sum + calls(a, name, budget)?)),
            _ => None,
        }
    }
    fn count(body: &Block, name: &str, budget: &mut usize) -> Option<usize> {
        body.iter().try_fold(0, |sum, s| {
            *budget = budget.checked_sub(1)?;
            Some(
                sum + match s {
                    Stmt::Return(e) | Stmt::Let(_, _, e) => calls(e, name, budget)?,
                    Stmt::If(cond, yes, no) => {
                        calls(cond, name, budget)?
                            + count(yes, name, budget)?
                            + count(no, name, budget)?
                    }
                    _ => return None,
                },
            )
        })
    }
    let scalar = |t: &Ty| matches!(t, Ty::Int | Ty::Bool | Ty::Float);
    f.sig.generics.is_empty()
        && f.sig.effects.is_empty()
        && scalar(&f.sig.result)
        && f.sig.params.iter().all(|(_, t)| scalar(t))
        && count(&f.body, &f.sig.name, &mut 20) == Some(2)
}

// A simple early return can run at the call site, before setting up a
// stack frame for the expanded body. Neither expression may call us again.
fn base_case(body: &[Stmt]) -> bool {
    let [Stmt::If(test, yes, no), _, ..] = body else {
        return false;
    };
    let (Kind::Binary(left, _, right), [Stmt::Return(result)]) = (&test.kind, yes.as_slice())
    else {
        return false;
    };
    let simple = |v: &Expr| {
        matches!(
            v.kind,
            Kind::Var(_) | Kind::Int(_) | Kind::Float(_) | Kind::Bool(_)
        )
    };
    no.is_empty() && simple(left) && simple(right) && simple(result)
}

fn declaration(out: &mut String, data: &Data) {
    writeln!(out, "#[derive(Clone, Debug, PartialEq)]").unwrap();
    let decl = format!("Data_{}{}", data.name, parameters(&data.params, false));
    match &data.shape {
        Shape::Opaque => unreachable!("opaque types are defined in the runtime"),
        Shape::Record(fields) => {
            writeln!(out, "struct {decl} {{").unwrap();
            for (n, t) in fields {
                writeln!(out, "field_{n}: {},", ty(t)).unwrap();
            }
        }
        Shape::Enum(tags) => {
            writeln!(out, "enum {decl} {{").unwrap();
            for (n, ts) in tags {
                writeln!(
                    out,
                    "Case_{n}{},",
                    tuple(&ts.iter().map(ty).collect::<Vec<_>>())
                )
                .unwrap();
            }
        }
    }
    out.push_str("}\n");
}

pub(crate) fn rust(mut program: Program, target: Target, mut out: String) -> String {
    if probes::mode().is_none() {
        lists::optimize(&mut program);
    }
    out.push('\n');
    let built_in = |d: &Data| {
        matches!(
            d.name.as_str(),
            "Json" | "HttpRequest" | "HttpResponse" | "HttpReply"
        )
    };
    for data in &program.types {
        if !built_in(data) {
            declaration(&mut out, data);
        }
    }
    for f in &program.functions {
        let s = &f.sig;
        let mut params = format!("{}(rt: &Runtime", parameters(&s.generics, true));
        for (name, t) in &s.params {
            let prefix = shared_parameter(t, !s.generics.is_empty());
            if *t == Ty::Text && prefix == "&" {
                write!(params, ", v_{name}: &str").unwrap();
            } else {
                write!(params, ", v_{name}: {prefix}{}", ty(t)).unwrap();
            }
        }
        write!(params, ") -> {}", ty(&s.result)).unwrap();
        // Generic parameters use the by-value ABI, even for collections.
        let mut owned = Vec::new();
        if !s.generics.is_empty() {
            owned.extend(s.params.iter().map(|(name, _)| name.clone()));
        }
        let mut body = scoped_block(&f.body, &program.functions, &owned);
        probes::enter(f, &mut body);
        let name = &s.name;
        let mut entry = format!("function_{name}");
        if probes::mode().is_none() && expand_recursion(f) {
            let mut first = None;
            if base_case(&f.body) {
                let mut args = String::from("rt");
                for (n, _) in &s.params {
                    write!(args, ",v_{n}").unwrap();
                }
                let guard = block(&f.body[..1]);
                writeln!(
                    out,
                    "#[inline(always)]\nfn {entry}{params} {{ {guard} descend_{name}({args}) }}"
                )
                .unwrap();
                writeln!(out, "#[inline(never)]").unwrap();
                entry = format!("descend_{name}");
                // Only the outermost test has already run. Nested calls
                // still evaluate their own guard and checked operations.
                first = Some(block(&f.body[1..]));
            }
            // Keep the existing five-level limit on recursive expansion.
            for level in 1..=5 {
                let next = format!("inline_{level}_{name}");
                let outer = first.take();
                let body = outer.as_ref().unwrap_or(&body);
                writeln!(
                    out,
                    "fn {entry}{params} {{ let function_{name}={next}; {body} }}"
                )
                .unwrap();
                writeln!(out, "#[inline(always)]").unwrap();
                entry = next;
            }
        }
        writeln!(out, "fn {entry}{params} {body}").unwrap();
    }
    let mut runner = String::new();
    if target == Target::Tests {
        for (i, (name, b)) in program.tests.iter().enumerate() {
            writeln!(out, "fn test_{i}(rt: &Runtime) {}", block(b)).unwrap();
            writeln!(runner, "println!(\"test {{}}\", {name:?}); test_{i}(&rt);").unwrap();
        }
        writeln!(runner, "println!(\"{} passed\");", program.tests.len()).unwrap();
    } else {
        runner.push_str("function_main(&rt);");
    }
    if probes::mode() == Some(Probes::Coverage) {
        runner.push_str("cov_finish();");
    }
    writeln!(
        out,
        "fn main() {{ let rt=Runtime::start();\n{runner}\nrt.finish(); }}"
    )
    .unwrap();
    // Console output alone needs neither stdin nor a line buffer.
    // All generated input sites use one of these two Runtime methods.
    if out.contains("rt.input(") || out.contains("rt.with_input(") {
        out.push_str(&source!("input.rs"));
    } else {
        out.push_str("type InputBuffer = ();\n");
    }
    // These independent built-ins can occur without an import (even
    // inside a user type). All Rust references use their explicit Data_
    // name. A matching literal can only retain an extra declaration.
    for data in &program.types {
        if built_in(data) && out.contains(&type_name(&data.name)) {
            declaration(&mut out, data);
        }
    }
    out
}
