//! Rust bootstrap backend. Only checked IR crosses this boundary.
use crate::{ir::*, Target};
use std::fmt::Write;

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
        _ => format!("&({})", place(e)),
    }
}

// Parameters are immutable. Pass concrete records and collections by
// reference, but clone at value uses (returning or saving an input).
// Generic functions retain their value ABI even when instantiated with
// a collection. The checker records all inferred type arguments on calls.
fn shared_parameter(t: &Ty, generic: bool) -> &'static str {
    if !generic && matches!(t, Ty::List(_) | Ty::Map(..) | Ty::Named(..)) {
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

fn expr(e: &Expr) -> String {
    let loc = format!("{}, {}", e.at.line, e.at.column);
    match &e.kind {
        Kind::Int(n) => format!("({n}i64)"),
        Kind::Float(n) => format!("({n:?}f64)"),
        Kind::Bool(b) => b.to_string(),
        Kind::Text(s) => format!("String::from({s:?})"),
        Kind::Var(_) | Kind::Field(..) => format!("({}).clone()", place(e)),
        Kind::Join(parts) => format!(
            "format!({:?}, {})",
            "{}".repeat(parts.len()),
            values(parts).join(", ")
        ),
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
        Kind::Batch(items, limit, n, fallible) => {
            let op = if *fallible { "try_map" } else { "batch" };
            format!(
                "rt.task_{op}({},{},{})",
                expr(items),
                expr(limit),
                worker(items, n)
            )
        }
        Kind::Serve(addr, count, n) => format!(
            "rt.serve({},{},|ctx,req|function_{n}(ctx,&req).into())",
            expr(addr),
            expr(count)
        ),
        Kind::Record(fields) => {
            let pairs = fields
                .iter()
                .map(|(n, v)| format!("field_{n}: {}", expr(v)))
                .collect::<Vec<_>>();
            format!("({} {{ {} }})", ty(&e.ty), pairs.join(", "))
        }
        Kind::Variant(n, args) => format!("{}{}", tag(&e.ty, n, false), tuple(&values(args))),
        Kind::Op(op, args) => builtin(*op, args, &loc),
        Kind::Unary(op, right) => {
            let r = expr(right);
            if e.ty == Ty::Int {
                format!("integer(({r}).checked_neg(), {loc})")
            } else {
                format!("({op}({r}))")
            }
        }
        Kind::Binary(left, op, right) => {
            let l = expr(left);
            let r = expr(right);
            match e.ty {
                Ty::Int => {
                    let method = match op.as_str() {
                        "+" => "add",
                        "-" => "sub",
                        "*" => "mul",
                        "/" => "div",
                        "%" => "rem",
                        _ => unreachable!(),
                    };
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
            let mut s = format!("(match {} {{", expr(subject));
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
                    ArmBody::Value(v) => expr(v),
                    ArmBody::Block(b, _) => block(b),
                };
                writeln!(s, "{pat} => {rhs},").unwrap();
            }
            s.push_str("})");
            s
        }
        Kind::Try(v) => format!("({}?)", expr(v)),
    }
}

fn builtin(op: Op, args: &[Expr], loc: &str) -> String {
    use Op::*;
    let arg = |i: usize| expr(&args[i]);
    let host = || place(&args[0]);
    match op {
        Standard(symbol) if symbol.starts_with("text_") => {
            let inputs = args.iter().map(borrow).collect::<Vec<_>>();
            format!("rt.{symbol}({})", inputs.join(","))
        }
        Standard(symbol) => format!(
            "rt.{symbol}({})",
            args.iter().map(expr).collect::<Vec<_>>().join(",")
        ),
        Print => format!("rt.output(({}).to_string())", host()),
        Str => format!("({}).to_string()", host()),
        Input => "rt.input()".into(),
        Clock => "rt.now_ms()".into(),
        Assert => format!("check({}, {loc})", arg(0)),
        AssertEq => format!("check_eq({}, {}, {loc})", arg(0), arg(1)),
        Len if args[0].ty == Ty::Text => format!("(({}).chars().count() as i64)", host()),
        Len => format!("(({}).len() as i64)", host()),
        Get if matches!(args[0].ty, Ty::Map(..)) => {
            format!("({}).get(&({})).cloned()", host(), arg(1))
        }
        Get => format!("sequence_get(&({}),{})", host(), arg(1)),
        Set => format!("sequence_set({},{},{})", arg(0), arg(1), arg(2)),
        Push => format!("{{let mut xs={}; xs.push({}); xs}}", arg(0), arg(1)),
        Put => format!(
            "{{let mut xs={}; xs.insert({},{}); xs}}",
            arg(0),
            arg(1),
            arg(2)
        ),
        Remove => format!("{{let mut xs={}; xs.remove(&({})); xs}}", arg(0), arg(1)),
        Contains if matches!(args[0].ty, Ty::Map(..)) => {
            format!("({}).contains_key(&({}))", host(), arg(1))
        }
        Contains => format!("({}).contains(&({}))", host(), arg(1)),
        Keys => format!("({}).keys().cloned().collect::<Vec<_>>()", host()),
        Values => format!("({}).values().cloned().collect::<Vec<_>>()", host()),
        IsSome => format!("({}).is_some()", host()),
        IsOk => format!("({}).is_ok()", host()),
        UnwrapOr => format!("({}).unwrap_or({})", arg(0), arg(1)),
        ParseInt => format!(
            "({}).parse::<i64>().map_err(|_| String::from(\"invalid integer\"))",
            host()
        ),
        Trim => format!("({}).trim().to_owned()", host()),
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
                    return format!(
                        "{{let key={}; let item={}; v_{name}.insert(key,item);}}",
                        expr(&args[1]),
                        expr(&args[2])
                    )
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
fn block(stmts: &Block) -> String {
    let mut out = String::from("{\n");
    for stmt in stmts {
        match stmt {
            Stmt::Let(n, mutable, v) => {
                let prefix = if *mutable { "mut " } else { "" };
                writeln!(out, "let {prefix}v_{n}: {} = {};", ty(&v.ty), expr(v))
            }
            Stmt::Set(n, v) => writeln!(out, "{}", assignment(n, v)),
            Stmt::Return(v) => writeln!(out, "return {};", expr(v)),
            Stmt::If(cond, a, b) => {
                writeln!(out, "if {} {} else {}", expr(cond), block(a), block(b))
            }
            Stmt::While(cond, b) => writeln!(out, "while {} {}", expr(cond), block(b)),
            Stmt::For(n, first, last, body) => {
                let iter = match last {
                    Some(end) => format!("({})..({})", expr(first), expr(end)),
                    None if matches!(first.ty, Ty::Map(..)) => {
                        format!("({}).into_keys()", expr(first))
                    }
                    None => expr(first),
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

// Only imported standard modules can introduce calls to these implementations.
// Always keep the startup checks for runtime arguments and TLS configuration,
// and the Task type, which can occur in signatures without a task import.
pub(crate) fn runtime_sources(access: &crate::project::Access) -> Vec<&'static str> {
    let mut sources = vec![
        include_str!("runtime.rs"),
        include_str!("runtime/stdlib.rs"),
        include_str!("runtime/tasks.rs"),
        include_str!("runtime/transport.rs"),
    ];
    if access.imports_standard("json") {
        sources.push(include_str!("runtime/json.rs"));
    }
    if access.imports_standard("fs") {
        sources.push(include_str!("runtime/files.rs"));
    }
    if access.imports_standard("http") {
        sources.push(include_str!("runtime/http.rs"));
        sources.push(include_str!("runtime/server.rs"));
    }
    sources
}

pub(crate) fn rust(program: &Program, target: Target, sources: Vec<&str>) -> String {
    let mut out = sources.join("\n");
    out.push('\n');
    for data in &program.types {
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
    for f in &program.functions {
        let s = &f.sig;
        write!(
            out,
            "fn function_{}{}(rt: &Runtime",
            s.name,
            parameters(&s.generics, true)
        )
        .unwrap();
        for (name, t) in &s.params {
            let prefix = shared_parameter(t, !s.generics.is_empty());
            write!(out, ", v_{name}: {prefix}{}", ty(t)).unwrap();
        }
        writeln!(out, ") -> {} {}", ty(&s.result), block(&f.body)).unwrap();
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
    writeln!(
        out,
        "fn main() {{ let rt=Runtime::start();\n{runner}\nrt.finish(); }}"
    )
    .unwrap();
    out
}
