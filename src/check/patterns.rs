use super::*;
impl Context<'_> {
    pub(super) fn match_expr(
        &mut self,
        at: Pos,
        subject: &ast::Expr,
        arms: &[ast::Arm],
        hint: Option<&Ty>,
    ) -> Result<(Ty, Kind)> {
        let value = self.expr(subject, None)?;
        let (owner, variants) = match &value.ty {
            Ty::Bool => (
                "Bool",
                vec![("false".to_string(), vec![]), ("true".to_string(), vec![])],
            ),
            Ty::Named(n, args) => {
                self.table.access.check(at, n)?;
                let d = self.table.data(n).unwrap();
                let Shape::Enum(tags) = &d.shape else {
                    return Err(at.error("E065", "expected an enum or Bool in match"));
                };
                let bindings = d.params.iter().cloned().zip(args.iter().cloned()).collect();
                (
                    n.as_str(),
                    tags.iter()
                        .map(|(t, ts)| {
                            (
                                t.clone(),
                                ts.iter()
                                    .map(|t| substitute(t, &bindings).unwrap())
                                    .collect::<Vec<Ty>>(),
                            )
                        })
                        .collect(),
                )
            }
            _ => return Err(at.error("E065", "expected an enum or Bool in match")),
        };
        let mut seen = HashSet::new();
        let mut covered = false;
        let mut result = hint.cloned();
        let mut checked = vec![];
        for arm in arms {
            let loc = arm.tag.at;
            let (scope, name) = match arm.tag.text.rsplit_once("::") {
                Some((qualifier, name)) => (self.table.access.resolve(loc, qualifier)?, name),
                None => (owner.to_owned(), arm.tag.text.as_str()),
            };
            if covered || seen.len() == variants.len() || !seen.insert(name) {
                return Err(loc.error("E066", "duplicate or unreachable match arm"));
            }
            self.scopes.push(HashMap::new());
            let pattern = if name == "_" && arm.tag.text == "_" {
                if !arm.bindings.is_empty() {
                    return Err(loc.error("E065", "a wildcard has no payload"));
                }
                covered = true;
                Pattern::Wildcard
            } else {
                let (_, fields) = variants
                    .iter()
                    .find(|(s, _)| s == name && scope == owner)
                    .ok_or_else(|| {
                        loc.error(
                            "E065",
                            format!("unknown pattern '{}' for {owner}", arm.tag.text),
                        )
                    })?;
                if fields.len() != arm.bindings.len() {
                    return Err(
                        loc.error("E065", format!("{name} expects {} bindings", fields.len()))
                    );
                }
                for (n, t) in arm.bindings.iter().zip(fields) {
                    if n.text != "_" {
                        self.bind(n, t, false)?;
                    }
                }
                if value.ty == Ty::Bool {
                    Pattern::Bool(name == "true")
                } else {
                    Pattern::Variant(
                        name.to_owned(),
                        arm.bindings.iter().map(|n| n.text.clone()).collect(),
                    )
                }
            };
            let body = match &arm.body {
                ast::ArmBody::Block(b) => {
                    let (block, returns) = self.body(b)?;
                    if let Some(t) = &result {
                        same(loc, t, &Ty::Unit)?;
                    }
                    result = Some(Ty::Unit);
                    ArmBody::Block(block, returns)
                }
                ast::ArmBody::Value(e) => {
                    let v = self.expr(e, result.as_ref())?;
                    result = Some(v.ty.clone());
                    ArmBody::Value(v)
                }
            };
            self.scopes.pop();
            checked.push(Arm { pattern, body });
        }
        if !covered && seen.len() != variants.len() {
            let missing = variants
                .iter()
                .map(|(n, _)| n.as_str())
                .filter(|n| !seen.contains(*n))
                .collect::<Vec<_>>()
                .join(", ");
            return Err(at.error(
                "E067",
                format!("non-exhaustive match on {owner}. Missing {missing}"),
            ));
        }
        Ok((
            result.unwrap_or(Ty::Unit),
            Kind::Match(Box::new(value), checked),
        ))
    }
}
