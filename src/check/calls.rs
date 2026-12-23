use super::*;

type Argument<'a> = (Ty, &'a ast::Expr);
type Instantiation = (Ty, Vec<Ty>, Vec<Expr>);

pub(super) fn arity(name: &Name, expected: usize, actual: usize) -> Result<()> {
    if expected == actual {
        Ok(())
    } else {
        Err(name.at.error(
            "E054",
            format!(
                "{} expects {expected} argument(s), found {actual}",
                name.text
            ),
        ))
    }
}
fn positional(args: &[(Option<Name>, ast::Expr)]) -> Result<()> {
    for (label, _) in args {
        if let Some(n) = label {
            return Err(n
                .at
                .error("E055", "only record constructors accept named arguments"));
        }
    }
    Ok(())
}
fn nominal(d: &Data) -> Ty {
    Ty::Named(
        d.name.clone(),
        d.params.iter().cloned().map(Ty::Param).collect(),
    )
}

impl Context<'_> {
    // Bind explicit parameters, then use the expected result and the actual
    // argument types. Arguments are always emitted in source order.
    fn instantiate(
        &mut self,
        n: &Name,
        params: &[Generic],
        explicit: &[ast::Spec],
        output: &Ty,
        hint: Option<&Ty>,
        args: Vec<Argument<'_>>,
    ) -> Result<Instantiation> {
        let mut bindings = Subst::new();
        if !explicit.is_empty() {
            if params.len() != explicit.len() {
                return Err(n.at.error(
                    "E060",
                    format!("{} expects {} type arguments", n.text, params.len()),
                ));
            }
            for (name, spec) in params.iter().zip(explicit) {
                let t = self.resolve(spec)?;
                if name.key {
                    map_key(spec.name.at, &t)?;
                }
                bindings.insert(name.clone(), t);
            }
        }
        if let Some(ty) = hint {
            if let Some(result) = substitute(output, &bindings) {
                same(n.at, ty, &result)?;
            } else {
                infer(n.at, output, ty, &mut bindings)?;
            }
        }
        // A later argument can disambiguate an earlier None, Err or empty
        // collection. Retry only when the preceding pass learned a new type.
        let mut values: Vec<Option<Expr>> = (0..args.len()).map(|_| None).collect();
        loop {
            let before = bindings.len();
            let mut missing = None;
            for ((pattern, a), slot) in args.iter().zip(&mut values) {
                if slot.is_some() {
                    continue;
                }
                let expected = substitute(pattern, &bindings);
                let scope_count = self.scopes.len();
                match self.expr(a, expected.as_ref()) {
                    Ok(value) => {
                        stored(a.at, &value.ty)?;
                        infer(a.at, pattern, &value.ty, &mut bindings)?;
                        *slot = Some(value);
                    }
                    Err(e) if e.code == "E064" && expected.is_none() => {
                        self.scopes.truncate(scope_count);
                        missing.get_or_insert(e);
                    }
                    Err(e) => return Err(e),
                }
            }
            let Some(error) = missing else {
                break;
            };
            if before == bindings.len() {
                return Err(error);
            }
        }
        let values = values.into_iter().flatten().collect();
        let arguments = params
            .iter()
            .map(|p| {
                bindings.get(p).cloned().ok_or_else(|| {
                    n.at.error(
                        "E064",
                        format!("cannot infer {} for '{}'. Add a type annotation or explicit type arguments",p.name,n.text),
                    )
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let result = substitute(output, &bindings)
            .ok_or_else(|| n.at.error("E064", "incomplete return type"))?;
        Ok((result, arguments, values))
    }

    pub(super) fn call(
        &mut self,
        n: &Name,
        explicit: &[ast::Spec],
        args: &[(Option<Name>, ast::Expr)],
        hint: Option<&Ty>,
    ) -> Result<(Ty, Kind)> {
        let access = &self.table.access;
        if let Some(path) = access.standard(n.at, &n.text) {
            positional(args)?;
            if matches!(
                path.as_str(),
                "task::spawn"
                    | "task::join"
                    | "task::cancel"
                    | "task::map"
                    | "task::batch"
                    | "task::try_map"
                    | "task::batch_until"
                    | "task::batch_timeout"
                    | "sync::join_all"
                    | "sync::cancel_all"
                    | "sync::cancel_and_join"
                    | "testing::cases"
                    | "http::serve"
                    | "http::serve_parallel"
                    | "http::serve_keep_alive"
                    | "http::serve_stream"
            ) {
                return self.callback_call(n, &path, explicit, args, hint);
            }
            let spec = crate::stdlib::function(&path).ok_or_else(|| {
                n.at.error("E056", format!("unknown standard function '{}'", n.text))
            })?;
            arity(n, spec.params.len(), args.len())?;
            if let Some(effect) = spec.effect {
                self.effect(n, effect)?
            }
            let inputs = spec
                .params
                .into_iter()
                .zip(args)
                .map(|(ty, (_, arg))| (ty, arg))
                .collect();
            let (result, _, values) =
                self.instantiate(n, &[], explicit, &spec.result, hint, inputs)?;
            return Ok((result, Kind::Op(Op::Standard(spec.symbol), values)));
        }
        let resolved = access.resolve(n.at, &n.text)?;
        let name = resolved.as_str();
        access.check(n.at, name)?;
        if let Some(d) = self.table.data(name) {
            if matches!(d.shape, Shape::Opaque) {
                return Err(n.at.error("E090", "create tasks with task::spawn"));
            }
            let Shape::Record(fields) = &d.shape else {
                return Err(n
                    .at
                    .error("E056", "construct an enum using one of its variants"));
            };
            arity(n, fields.len(), args.len())?;
            let mut seen = HashSet::new();
            let mut labels = vec![];
            let mut inputs = vec![];
            for (label, a) in args {
                let field = label
                    .as_ref()
                    .ok_or_else(|| a.at.error("E055", "record fields need names"))?;
                unique(&mut seen, field)?;
                let (_, ty) = fields
                    .iter()
                    .find(|(key, _)| key == &field.text)
                    .ok_or_else(|| {
                        field
                            .at
                            .error("E052", format!("{name} has no field '{}'", field.text))
                    })?;
                labels.push(field.text.clone());
                inputs.push((ty.clone(), a));
            }
            let (ty, _, values) =
                self.instantiate(n, &d.params, explicit, &nominal(d), hint, inputs)?;
            return Ok((ty, Kind::Record(labels.into_iter().zip(values).collect())));
        }
        positional(args)?;
        if let Some(f) = self.table.function(name) {
            arity(n, f.params.len(), args.len())?;
            for effect in &f.effects {
                self.effect(n, *effect)?;
            }
            let inputs = f
                .params
                .iter()
                .zip(args)
                .map(|((_, ty), (_, expr))| (ty.clone(), expr))
                .collect();
            let (result, types, values) =
                self.instantiate(n, &f.generics, explicit, &f.result, hint, inputs)?;
            if self.function.is_some_and(|caller| caller.name == name)
                && types
                    .iter()
                    .zip(&f.generics)
                    .any(|(ty, p)| ty != &Ty::Param(p.clone()))
            {
                return Err(n
                    .at
                    .error("E060", "recursive calls must keep the same type arguments"));
            }
            return Ok((result, Kind::Call(name.into(), types, values)));
        }
        if BUILTINS.contains(&name) && !matches!(name, "Some" | "None" | "Ok" | "Err") {
            if !explicit.is_empty() {
                return Err(n
                    .at
                    .error("E060", "this builtin has no explicit type parameters"));
            }
            return self.builtin(n, args);
        }
        self.construct_tag(n, explicit, args, hint, false)
    }

    pub(super) fn construct_tag(
        &mut self,
        n: &Name,
        explicit: &[ast::Spec],
        args: &[(Option<Name>, ast::Expr)],
        hint: Option<&Ty>,
        bare: bool,
    ) -> Result<(Ty, Kind)> {
        let (owner, tag) = match n.text.rsplit_once("::") {
            Some((a, b)) => (Some(self.table.access.resolve(n.at, a)?), b),
            None => (None, n.text.as_str()),
        };
        let mut choices = Vec::new();
        for d in &self.table.data {
            if owner.as_ref().is_some_and(|s| *s != d.name) {
                continue;
            }
            if let Shape::Enum(tags) = &d.shape {
                if let Some((_, fields)) = tags.iter().find(|(name, _)| name == tag) {
                    if owner.is_none() && !self.table.access.open_enum(n.at, &d.name) {
                        continue;
                    }
                    choices.push((d, fields));
                }
            }
        }
        if choices.len() > 1 {
            if let Some(Ty::Named(t, _)) = hint {
                choices.retain(|(d, _)| d.name == *t);
            }
        }
        if choices.len() > 1 {
            return Err(n.at.error(
                "E061",
                format!("ambiguous variant {tag}. Qualify as Enum::{tag}"),
            ));
        }
        let Some((d, fields)) = choices.first().copied() else {
            return Err(if bare {
                n.at.error("E032", format!("unknown binding '{}'", n.text))
            } else {
                n.at.error(
                    "E056",
                    format!("unknown function, record or variant '{}'", n.text),
                )
            });
        };
        self.table.access.check(n.at, &d.name)?;
        arity(n, fields.len(), args.len())?;
        let inputs = fields
            .iter()
            .zip(args)
            .map(|(ty, (_, e))| (ty.clone(), e))
            .collect();
        let (result, _, values) =
            self.instantiate(n, &d.params, explicit, &nominal(d), hint, inputs)?;
        Ok((result, Kind::Variant(tag.into(), values)))
    }

    pub(super) fn get(&mut self, base: &ast::Expr, key: &ast::Expr) -> Result<(Ty, Kind)> {
        let host = self.expr(base, None)?;
        let (index, item) = match &host.ty {
            Ty::Map(k, v) => (k.as_ref(), v.as_ref()),
            Ty::Array(t, _) | Ty::List(t) => (&Ty::Int, t.as_ref()),
            _ => return Err(base.at.error("E063", format!("cannot index {}", host.ty))),
        };
        let k = self.expr(key, Some(index))?;
        Ok((Ty::option(item.clone()), Kind::Op(Op::Get, vec![host, k])))
    }

    fn builtin(&mut self, n: &Name, args: &[(Option<Name>, ast::Expr)]) -> Result<(Ty, Kind)> {
        let name = n.text.as_str();
        let count = match name {
            "input" | "now_ms" => 0,
            "push" | "get" | "contains" | "remove" | "assert_eq" | "unwrap_or" | "split" => 2,
            "set" | "put" => 3,
            _ => 1,
        };
        arity(n, count, args.len())?;
        if matches!(name, "print" | "input") {
            self.effect(n, Effect::Console)?;
        }
        if name == "now_ms" {
            self.effect(n, Effect::Clock)?;
        }
        let a = |i: usize| &args[i].1;
        if name == "get" {
            return self.get(a(0), a(1));
        }
        if count == 0 {
            return Ok(if name == "input" {
                (Ty::Text, Kind::Op(Op::Input, vec![]))
            } else {
                (Ty::Int, Kind::Op(Op::Clock, vec![]))
            });
        }
        let first = self.expr(a(0), None)?;
        let ty = first.ty.clone();
        let mut values = vec![first];
        let invalid = || n.at.error("E063", format!("'{name}' does not accept {ty}"));
        let (out, op) = match (name, &ty) {
            ("print" | "str", t) => {
                if !t.scalar() {
                    return Err(n
                        .at
                        .error("E050", format!("cannot format {ty}. Choose a scalar field")));
                }
                if name == "print" {
                    (Ty::Unit, Op::Print)
                } else {
                    (Ty::Text, Op::Str)
                }
            }
            ("assert", t) => {
                same(a(0).at, &Ty::Bool, t)?;
                (Ty::Unit, Op::Assert)
            }
            ("assert_eq", t) => {
                if t == &Ty::Unit {
                    return Err(n.at.error("E030", "cannot compare Unit values"));
                }
                values.push(self.expr(a(1), Some(t))?);
                (Ty::Unit, Op::AssertEq)
            }
            ("len", Ty::Text | Ty::Array(..) | Ty::List(_) | Ty::Map(..)) => (Ty::Int, Op::Len),
            ("trim", Ty::Text) => (Ty::Text, Op::Trim),
            ("parse_int", Ty::Text) => (Ty::result(Ty::Int, Ty::Text), Op::ParseInt),
            ("split", Ty::Text) => {
                values.push(self.expr(a(1), Some(&Ty::Text))?);
                (Ty::List(Box::new(Ty::Text)), Op::Split)
            }
            ("push", Ty::List(t)) => {
                values.push(self.expr(a(1), Some(t))?);
                (ty, Op::Push)
            }
            ("set", Ty::List(t) | Ty::Array(t, _)) => {
                values.push(self.expr(a(1), Some(&Ty::Int))?);
                values.push(self.expr(a(2), Some(t))?);
                (Ty::option(ty), Op::Set)
            }
            ("put", Ty::Map(k, v)) => {
                values.push(self.expr(a(1), Some(k))?);
                values.push(self.expr(a(2), Some(v))?);
                (ty, Op::Put)
            }
            ("remove", Ty::Map(k, _)) => {
                values.push(self.expr(a(1), Some(k))?);
                (ty, Op::Remove)
            }
            ("contains", Ty::Map(t, _) | Ty::List(t) | Ty::Array(t, _)) => {
                values.push(self.expr(a(1), Some(t))?);
                (Ty::Bool, Op::Contains)
            }
            ("keys", Ty::Map(k, _)) => (Ty::List(k.clone()), Op::Keys),
            ("values", Ty::Map(_, v)) => (Ty::List(v.clone()), Op::Values),
            ("is_some", t) if t.as_named("Option").is_some() => (Ty::Bool, Op::IsSome),
            ("is_ok", t) if t.as_named("Result").is_some() => (Ty::Bool, Op::IsOk),
            ("unwrap_or", Ty::Named(n, ts)) if n == "Option" || n == "Result" => {
                values.push(self.expr(a(1), Some(&ts[0]))?);
                (ts[0].clone(), Op::UnwrapOr)
            }
            _ => return Err(invalid()),
        };
        Ok((out, Kind::Op(op, values)))
    }
}
