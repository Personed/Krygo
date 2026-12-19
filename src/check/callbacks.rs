//! The function argument of a higher-order primitive is resolved statically.
//! Function values cannot escape a call or acquire undeclared effects.
use super::*;
use calls::arity;

impl Context<'_> {
    fn callback(&self, arg: &ast::Expr) -> Result<Signature> {
        let ast::Kind::Var(n) = &arg.kind else {
            return Err(arg.at.error("E090", "expected a named function"));
        };
        let symbol = self.table.access.resolve(n.at, &n.text)?;
        let f = self
            .table
            .functions
            .iter()
            .find(|f| f.name == symbol)
            .ok_or_else(|| arg.at.error("E090", "expected an accessible function"))?;
        if !f.generics.is_empty() || f.params.len() != 1 || f.result == Ty::Unit {
            return Err(n.at.error(
                "E090",
                "callback must take one argument, return a value and have no type parameters",
            ));
        }
        Ok(f.clone())
    }

    pub(super) fn callback_call(
        &mut self,
        n: &Name,
        path: &str,
        explicit: &[ast::Spec],
        args: &[(Option<Name>, ast::Expr)],
        hint: Option<&Ty>,
    ) -> Result<(Ty, Kind)> {
        if !explicit.is_empty() {
            return Err(n
                .at
                .error("E060", "this operation infers its type arguments"));
        }
        match path {
            "task::spawn" => {
                arity(n, 1, args.len())?;
                let expected = hint.and_then(|t| t.as_named("Task")).map(|ts| &ts[0]);
                let work = self.expr(&args[0].1, expected)?;
                let Kind::Call(name, types, inputs) = work.kind else {
                    return Err(n
                        .at
                        .error("E090", "spawn expects a call to a pure Krygo function"));
                };
                let callee = self
                    .table
                    .functions
                    .iter()
                    .find(|f| f.name == name)
                    .unwrap();
                if !callee.effects.is_empty() || work.ty == Ty::Unit {
                    return Err(n
                        .at
                        .error("E090", "workers must be pure and return a value"));
                }
                Ok((
                    Ty::Named("Task".into(), vec![work.ty]),
                    Kind::Spawn(name, types, inputs),
                ))
            }
            "task::join" => {
                arity(n, 1, args.len())?;
                let work = self.expr(&args[0].1, None)?;
                let args = work
                    .ty
                    .as_named("Task")
                    .ok_or_else(|| n.at.error("E090", "join expects a Task<T>"))?;
                Ok((
                    args[0].clone(),
                    Kind::Op(Op::Standard("task_join"), vec![work]),
                ))
            }
            "task::map" => {
                arity(n, 2, args.len())?;
                let f = self.callback(&args[1].1)?;
                if !f.effects.is_empty() {
                    return Err(n.at.error("E090", "map requires a pure worker"));
                }
                let input =
                    self.expr(&args[0].1, Some(&Ty::List(Box::new(f.params[0].1.clone()))))?;
                Ok((
                    Ty::List(Box::new(f.result)),
                    Kind::ParallelMap(Box::new(input), f.name),
                ))
            }
            "http::serve" => {
                arity(n, 3, args.len())?;
                self.effect(n, Effect::Listen)?;
                let address = self.expr(&args[0].1, Some(&Ty::Text))?;
                let count = self.expr(&args[1].1, Some(&Ty::Int))?;
                let f = self.callback(&args[2].1)?;
                if f.params[0].1.as_named("HttpRequest").is_none()
                    || (f.result.as_named("HttpReply").is_none()
                        && f.result.as_named("HttpResponse").is_none())
                    || f.effects.contains(&Effect::Listen)
                {
                    return Err(args[2].1.at.error("E091","expected a handler (HttpRequest) -> HttpReply or HttpResponse without Listen"));
                }
                for e in f.effects {
                    self.effect(n, e)?
                }
                Ok((
                    Ty::result(Ty::Int, Ty::Text),
                    Kind::Serve(Box::new(address), Box::new(count), f.name),
                ))
            }
            _ => unreachable!(),
        }
    }
}
