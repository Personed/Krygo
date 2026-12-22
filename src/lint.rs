//! Lints run after the normal language and effect checks.
use crate::{ast::*, check, project, Diagnostic, Result};

pub fn lint_package(
    root: &str,
    source: &str,
    packages: &[String],
    mut load: impl FnMut(&str) -> std::result::Result<String, String>,
) -> Result<Vec<Diagnostic>> {
    let (module, access) = project::collect(root, source, packages, &mut load)?;
    check::check_only(&module, access)?;
    let mut findings = vec![];
    for f in &module.functions {
        visit(&f.body, &mut findings)
    }
    for (_, body) in &module.tests {
        visit(body, &mut findings)
    }
    findings.sort_by_key(|d| (d.at.file, d.at.line, d.at.column));
    Ok(findings)
}

fn writes(stmts: &Block, n: &str) -> bool {
    stmts.iter().any(|s| match s {
        Stmt::Assign(name, _) => name.text == n,
        Stmt::If(_, a, b) => writes(a, n) || writes(b, n),
        Stmt::For(_, _, _, b) | Stmt::While(_, b) => writes(b, n),
        Stmt::Do(e) | Stmt::Bind { value: e, .. } | Stmt::Return(_, e) => match &e.kind {
            Kind::Match(_, arms) => arms
                .iter()
                .any(|a| matches!(&a.body,ArmBody::Block(body) if writes(body,n))),
            _ => false,
        },
    })
}
fn visit(block: &Block, out: &mut Vec<Diagnostic>) {
    for stmt in block {
        match stmt {
            Stmt::Bind {
                mutable: true,
                name,
                ..
            } if !writes(block, &name.text) => out.push(name.at.error(
                "L001",
                format!("'{}' is never reassigned. Use let", name.text),
            )),
            Stmt::Assign(name, e) if matches!(&e.kind,Kind::Var(rhs) if rhs.text==name.text) => {
                out.push(name.at.error("L002", "assignment to the same binding"))
            }
            Stmt::If(cond, a, b) => {
                if matches!(cond.kind, Kind::Bool(_)) {
                    out.push(cond.at.error("L003", "constant condition"))
                }
                visit(a, out);
                visit(b, out)
            }
            Stmt::While(cond, body) => {
                if matches!(cond.kind, Kind::Bool(false)) {
                    out.push(cond.at.error("L003", "loop body never executes"))
                }
                visit(body, out)
            }
            Stmt::For(_, _, _, b) => visit(b, out),
            Stmt::Do(e) | Stmt::Bind { value: e, .. } | Stmt::Return(_, e) | Stmt::Assign(_, e) => {
                if let Kind::Match(_, arms) = &e.kind {
                    for arm in arms {
                        if let ArmBody::Block(b) = &arm.body {
                            visit(b, out)
                        }
                    }
                }
            }
        }
    }
}
