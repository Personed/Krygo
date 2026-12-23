//! Opt-in instrumentation for test coverage and replay inspection. Keep the
//! normal emitter and generated release program free of runtime probes.
use super::*;
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Probes {
    Replay,
    Coverage,
}
thread_local! {
    static MODE: Cell<Option<Probes>> = const { Cell::new(None) };
    static POINTS:RefCell<BTreeSet<(usize,usize)>> = const { RefCell::new(BTreeSet::new()) };
}
pub(super) fn mode() -> Option<Probes> {
    MODE.with(Cell::get)
}
pub(crate) fn generate(program: Program, target: Target, mut out: String, mode: Probes) -> String {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            MODE.with(|m| m.set(None));
            POINTS.with(|p| p.borrow_mut().clear());
        }
    }
    let _reset = Reset;
    MODE.with(|m| m.set(Some(mode)));
    match mode {
        Probes::Replay => out.push_str(&source!("debug.rs")),
        Probes::Coverage => out.push_str(&source!("coverage.rs")),
    }
    let mut code = super::rust(program, target, out);
    if mode == Probes::Coverage {
        POINTS.with(|p| {
            code.push_str("static COVERAGE_SITES:&[(usize,usize)]=&[");
            for (file, line) in p.borrow().iter() {
                write!(code, "({file},{line}),").unwrap()
            }
            code.push_str("];\n");
        });
    }
    code
}

pub(super) fn enter(f: &Function, body: &mut String) {
    if mode() != Some(Probes::Replay) {
        return;
    }
    let mut head = format!(
        "let _frame=dbg_enter({:?},{},{});",
        f.sig.name, f.at.file, f.at.line
    );
    for (name, _) in &f.sig.params {
        write!(head, "dbg_var({name:?},&v_{name},true);").unwrap()
    }
    body.insert_str(1, &head);
}

pub(super) fn block_with_probes(stmts: &[Stmt], mode: Probes) -> String {
    let mut text = String::from("{\n");
    let debug = mode == Probes::Replay;
    if debug {
        text.push_str("let _scope=dbg_scope();\n")
    }
    let binding = |name: &str, fresh: bool| {
        if debug {
            format!("dbg_var({name:?},&v_{name},{fresh});")
        } else {
            String::new()
        }
    };
    for stmt in stmts {
        let at = match stmt {
            Stmt::Let(_, _, e)
            | Stmt::Set(_, e)
            | Stmt::Eval(e)
            | Stmt::Return(e)
            | Stmt::If(e, ..)
            | Stmt::While(e, _)
            | Stmt::For(_, e, ..) => e.at,
        };
        let (file, line) = (at.file, at.line);
        if debug {
            writeln!(text, "dbg_line({file},{line});").unwrap()
        } else {
            POINTS.with(|sites| sites.borrow_mut().insert((file, line)));
            writeln!(text, "cov_hit({file},{line});").unwrap()
        }
        match stmt {
            Stmt::Let(n, m, v) => writeln!(
                text,
                "let {}v_{n}:{}={};{}",
                if *m { "mut " } else { "" },
                ty(&v.ty),
                expr(v),
                binding(n, true)
            ),
            Stmt::Set(n, v) => writeln!(text, "{}{}", assignment(n, v), binding(n, false)),
            Stmt::Return(v) => writeln!(text, "return {};", expr(v)),
            Stmt::If(c, y, n) => writeln!(text, "if {} {} else {}", expr(c), block(y), block(n)),
            Stmt::While(c, b) => writeln!(text, "while {} {}", expr(c), block(b)),
            Stmt::For(n, first, last, b) => {
                let iter = match last {
                    Some(last) => format!("({})..({})", expr(first), expr(last)),
                    None if matches!(first.ty, Ty::Map(..)) => {
                        format!("({}).into_keys()", expr(first))
                    }
                    None => expr(first),
                };
                let mut body = block(b);
                if debug {
                    body = format!("{{let _loop=dbg_scope();{}{body}}}", binding(n, true))
                }
                writeln!(text, "for v_{n} in {iter} {body}")
            }
            Stmt::Eval(v) => writeln!(text, "{};", expr(v)),
        }
        .unwrap()
    }
    text.push('}');
    text
}
