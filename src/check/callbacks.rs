//! The function argument of a higher-order primitive is resolved statically.
//! Function values cannot escape a call or acquire undeclared effects.
use super::*;
use calls::arity;

impl Context<'_> {
    fn callback(&self, arg: &ast::Expr, params: usize) -> Result<Signature> {
        let ast::Kind::Var(n) = &arg.kind else {
            return Err(arg.at.error("E090", "expected a named function"));
        };
        let symbol = self.table.access.resolve(n.at, &n.text)?;
        let f = self
            .table
            .function(&symbol)
            .ok_or_else(|| arg.at.error("E090", "expected an accessible function"))?;
        if !f.generics.is_empty() || f.params.len() != params || f.result == Ty::Unit {
            return Err(n.at.error(
                "E090",
                if params==1 {"callback must take one argument, return a value and have no type parameters"}else{"stream callback must take two arguments and return a value without type parameters"},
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
                let callee = self.table.function(&name).unwrap();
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
            "task::join" | "task::cancel" => {
                arity(n, 1, args.len())?;
                let work = self.expr(&args[0].1, None)?;
                let args = work
                    .ty
                    .as_named("Task")
                    .ok_or_else(|| n.at.error("E090", "join expects a Task<T>"))?;
                if path == "task::cancel" {
                    return Ok((Ty::Unit, Kind::Op(Op::Standard("task_cancel"), vec![work])));
                }
                Ok((
                    args[0].clone(),
                    Kind::Op(Op::Standard("task_join"), vec![work]),
                ))
            }
            "sync::join_all" | "sync::cancel_all" | "sync::cancel_and_join" => {
                arity(n, 1, args.len())?;
                let tasks = self.expr(&args[0].1, None)?;
                let Ty::List(element) = &tasks.ty else {
                    return Err(n.at.error("E090", "expected a List<Task<T>>"));
                };
                let ty = element
                    .as_named("Task")
                    .ok_or_else(|| n.at.error("E090", "expected a List<Task<T>>"))?;
                let list = Ty::List(Box::new(ty[0].clone()));
                let (output, op) = match path {
                    "sync::cancel_all" => (Ty::Unit, "sync_cancel_all"),
                    "sync::cancel_and_join" => (list, "sync_cancel_and_join"),
                    _ => (list, "sync_join_all"),
                };
                Ok((output, Kind::Op(Op::Standard(op), vec![tasks])))
            }
            "task::map" | "testing::cases" => {
                arity(n, 2, args.len())?;
                let f = self.callback(&args[1].1, 1)?;
                if path == "testing::cases" && (!f.effects.is_empty() || f.result != Ty::Bool) {
                    return Err(n
                        .at
                        .error("E090", "cases requires a pure predicate returning Bool"));
                }
                if !f.effects.is_empty() {
                    return Err(n.at.error("E090", "map requires a pure worker"));
                }
                let input =
                    self.expr(&args[0].1, Some(&Ty::List(Box::new(f.params[0].1.clone()))))?;
                let ty = Ty::List(Box::new(f.result));
                let kind = Kind::ParallelMap(Box::new(input), f.name);
                if path == "testing::cases" {
                    let results = Expr { at: n.at, ty, kind };
                    Ok((
                        Ty::result(Ty::Int, Ty::Text),
                        Kind::Op(Op::Standard("testing_cases"), vec![results]),
                    ))
                } else {
                    Ok((ty, kind))
                }
            }
            "task::batch" | "task::try_map" | "task::batch_until" | "task::batch_timeout" => {
                let timed = path == "task::batch_timeout";
                arity(n, if timed { 4 } else { 3 }, args.len())?;
                let worker = &args.last().unwrap().1;
                let f = self.callback(worker, 1)?;
                for effect in f.effects {
                    if !matches!(effect, Effect::Clock | Effect::FileRead | Effect::Network) {
                        return Err(worker.at.error(
                            "E090",
                            "batch workers may only use Clock, FileRead and Network",
                        ));
                    }
                    self.effect(n, effect)?;
                }
                let input =
                    self.expr(&args[0].1, Some(&Ty::List(Box::new(f.params[0].1.clone()))))?;
                let limit = self.expr(&args[1].1, Some(&Ty::Int))?;
                let list = |ty| Ty::List(Box::new(ty));
                let (result, mode) = match path {
                    "task::try_map" => {
                        let types = f.result.as_named("Result").ok_or_else(|| {
                            worker
                                .at
                                .error("E090", "try_map expects a worker returning Result<T, E>")
                        })?;
                        (
                            Ty::result(list(types[0].clone()), types[1].clone()),
                            BatchMode::TryMap,
                        )
                    }
                    "task::batch_until" => {
                        let types = f.result.as_named("Option").ok_or_else(|| {
                            worker
                                .at
                                .error("E090", "batch_until expects a worker returning Option<T>")
                        })?;
                        (Ty::option(list(types[0].clone())), BatchMode::Until)
                    }
                    "task::batch_timeout" => {
                        self.effect(n, Effect::Clock)?;
                        let timeout = self.expr(&args[2].1, Some(&Ty::Int))?;
                        (
                            Ty::result(list(f.result), Ty::Text),
                            BatchMode::Timeout(Box::new(timeout)),
                        )
                    }
                    _ => (list(f.result), BatchMode::All),
                };
                Ok((
                    result,
                    Kind::Batch(Box::new(input), Box::new(limit), f.name, mode),
                ))
            }
            "http::serve"
            | "http::serve_parallel"
            | "http::serve_keep_alive"
            | "http::serve_stream" => {
                arity(n, 3, args.len())?;
                self.effect(n, Effect::Listen)?;
                let address = self.expr(&args[0].1, Some(&Ty::Text))?;
                let count = self.expr(&args[1].1, Some(&Ty::Int))?;
                let stream = path == "http::serve_stream";
                let f = self.callback(&args[2].1, if stream { 2 } else { 1 })?;
                if path == "http::serve_parallel" && !f.effects.is_empty() {
                    return Err(args[2]
                        .1
                        .at
                        .error("E091", "serve_parallel requires a pure handler"));
                }
                if stream && (f.params[1].1 != Ty::Int || f.result != Ty::Text) {
                    return Err(n.at.error(
                        "E091",
                        "expected a (HttpRequest, Int) -> String stream producer",
                    ));
                }
                if f.params[0].1.as_named("HttpRequest").is_none()
                    || (!stream
                        && f.result.as_named("HttpReply").is_none()
                        && f.result.as_named("HttpResponse").is_none())
                    || f.effects.contains(&Effect::Listen)
                {
                    return Err(args[2].1.at.error("E091","expected a handler (HttpRequest) -> HttpReply or HttpResponse without Listen"));
                }
                // Both HTTP control operations require Clock; the checker
                // propagates effects through every call in the handler.
                let control = f.effects.contains(&Effect::Clock);
                for e in f.effects {
                    self.effect(n, e)?
                }
                Ok((
                    Ty::result(Ty::Int, Ty::Text),
                    Kind::Serve(
                        Box::new(address),
                        Box::new(count),
                        f.name,
                        match path {
                            "http::serve_stream" => "Stream",
                            "http::serve_keep_alive" => "Persistent",
                            "http::serve_parallel" => "Parallel",
                            _ => "Once",
                        },
                        control,
                    ),
                ))
            }
            _ => unreachable!(),
        }
    }
}
