use super::*;
use ast::Kind as A;

fn binary_type(op: &str, ty: &Ty) -> Option<Ty> {
    match (op, ty) {
        ("==" | "!=", t) if t != &Ty::Unit => Some(Ty::Bool),
        ("&&" | "||", Ty::Bool) | ("<" | ">" | "<=" | ">=", Ty::Int | Ty::Float | Ty::Text) => {
            Some(Ty::Bool)
        }
        ("+", Ty::Text) | ("+" | "-" | "*" | "/" | "%", Ty::Int | Ty::Float) => Some(ty.clone()),
        _ => None,
    }
}

// A single return over parameters and literals needs neither scope maps
// nor an owned IR tree in check mode. Only accept an exact type match.
// Anything involving resolution, interpolation or an error takes the full
// path, preserving its diagnostics and all backend checks.
pub(super) fn scalar_return(sig: &Signature, body: &ast::Block) -> bool {
    fn infer(e: &ast::Expr, sig: &Signature) -> Option<Ty> {
        match &e.kind {
            A::Int(_) => Some(Ty::Int),
            A::Float(_) => Some(Ty::Float),
            A::Bool(_) => Some(Ty::Bool),
            A::Text(s) if !s.contains(['{', '}']) => Some(Ty::Text),
            A::Var(n) => sig
                .params
                .iter()
                .find(|(p, _)| p == &n.text)
                .map(|(_, t)| t)
                .filter(|t| t.scalar())
                .cloned(),
            A::Binary(l, op, r) => {
                let left = infer(l, sig)?;
                if left != infer(r, sig)? {
                    return None;
                }
                binary_type(op, &left)
            }
            _ => None,
        }
    }
    matches!(body.as_slice(), [ast::Stmt::Return(_, e)] if infer(e, sig).as_ref() == Some(&sig.result))
}

impl Context<'_> {
    pub(super) fn expr(&mut self, e: &ast::Expr, hint: Option<&Ty>) -> Result<Expr> {
        let at = e.at;
        let (ty, kind) = match &e.kind {
            A::Int(n) => (Ty::Int, Kind::Int(*n)),
            A::Float(n) => (Ty::Float, Kind::Float(*n)),
            A::Bool(v) => (Ty::Bool, Kind::Bool(*v)),
            A::Text(s) => (Ty::Text, self.interpolate(at, s)?),
            A::Var(name) => match self.find(name) {
                Some(binding) => (binding.ty.clone(), Kind::Var(name.text.clone())),
                None => self.construct_tag(name, &[], &[], hint, true)?,
            },
            A::Call(name, params, args) => self.call(name, params, args, hint)?,
            A::Field(base, n) => {
                let object = self.expr(base, None)?;
                self.field(object, n)?
            }
            A::Unary(op, rhs) => {
                let right = self.expr(rhs, None)?;
                match (op.as_str(), &right.ty) {
                    ("-", &Ty::Int | &Ty::Float) | ("!", &Ty::Bool) => {
                        (right.ty.clone(), Kind::Unary(op.clone(), Box::new(right)))
                    }
                    _ => return Err(at.error("E051", format!("cannot apply {op} to {}", right.ty))),
                }
            }
            A::Binary(l, op, r) => {
                let left = self.expr(l, None)?;
                let right = self.expr(r, Some(&left.ty))?;
                let ty = binary_type(op, &left.ty).ok_or_else(|| {
                    at.error(
                        "E051",
                        format!("operator '{op}' is unavailable on {}", left.ty),
                    )
                })?;
                (
                    ty,
                    Kind::Binary(Box::new(left), op.clone(), Box::new(right)),
                )
            }
            A::Items(items, repeat) => {
                let mut item_ty = hint.and_then(Ty::item).cloned();
                let mut checked = vec![];
                for item in items {
                    let value = self.expr(item, item_ty.as_ref())?;
                    stored(item.at, &value.ty)?;
                    item_ty = Some(value.ty.clone());
                    checked.push(value);
                }
                let el = Box::new(item_ty.ok_or_else(|| {
                    at.error("E064", "empty sequence needs a List or Array type")
                })?);
                if let Some(n) = repeat {
                    (
                        Ty::Array(el, *n),
                        Kind::Repeat(Box::new(checked.remove(0)), *n),
                    )
                } else {
                    let ty = if matches!(hint, Some(Ty::Array(..))) {
                        Ty::Array(el, items.len())
                    } else {
                        Ty::List(el)
                    };
                    (ty, Kind::Items(checked))
                }
            }
            A::Map(pairs) => {
                let mut types = match hint {
                    Some(Ty::Map(k, v)) => Some((k.clone(), v.clone())),
                    _ => None,
                };
                let mut checked = vec![];
                for (key, value) in pairs {
                    let k = self.expr(key, types.as_ref().map(|(k, _)| k.as_ref()))?;
                    map_key(key.at, &k.ty)?;
                    let v = self.expr(value, types.as_ref().map(|(_, v)| v.as_ref()))?;
                    stored(value.at, &v.ty)?;
                    types = Some((Box::new(k.ty.clone()), Box::new(v.ty.clone())));
                    checked.push((k, v));
                }
                let (k, v) =
                    types.ok_or_else(|| at.error("E064", "empty map needs Map<Key, Value>"))?;
                (Ty::Map(k, v), Kind::Map(checked))
            }
            A::Index(base, key) => self.get(base, key)?,
            A::Match(subject, arms) => self.match_expr(at, subject, arms, hint)?,
            A::Try(inner) => {
                let v = self.expr(inner, None)?;
                let output = self.function.map(|f| &f.result);
                let ty=match (&v.ty,output){
                    (Ty::Named(n,ts),Some(Ty::Named(ret,rs))) if n==ret && (n=="Option" || n=="Result" && ts[1]==rs[1])=>ts[0].clone(),
                    _=>return Err(at.error("E069","'?' needs a function returning the same Option or Result family and error type")),
                };
                (ty, Kind::Try(Box::new(v)))
            }
        };
        if let Some(expected) = hint {
            same(at, expected, &ty)?;
        }
        Ok(Expr { at, ty, kind })
    }

    fn field(&self, base: Expr, name: &Name) -> Result<(Ty, Kind)> {
        if let Ty::Named(n, ts) = &base.ty {
            let data = self.table.data(n).unwrap();
            self.table.access.check(name.at, n)?;
            if let Shape::Record(fields) = &data.shape {
                if let Some((_, ty)) = fields.iter().find(|(s, _)| s == &name.text) {
                    let subst = data
                        .params
                        .iter()
                        .cloned()
                        .zip(ts.iter().cloned())
                        .collect();
                    let ty = substitute(ty, &subst).unwrap();
                    return Ok((ty, Kind::Field(Box::new(base), name.text.clone())));
                }
            }
        }
        Err(name
            .at
            .error("E052", format!("{} has no field '{}'", base.ty, name.text)))
    }

    fn interpolate(&self, at: Pos, text: &str) -> Result<Kind> {
        let mut chars = text.chars().peekable();
        let mut literal = String::new();
        let mut parts = vec![];
        let lit = |s| Expr {
            at,
            ty: Ty::Text,
            kind: Kind::Text(s),
        };
        while let Some(c) = chars.next() {
            match c {
                '{' | '}' if chars.peek() == Some(&c) => {
                    chars.next();
                    literal.push(c);
                }
                '}' => return Err(at.error("E053", "unmatched '}'. Use '}}' for a literal brace")),
                '{' => {
                    if !literal.is_empty() {
                        parts.push(lit(std::mem::take(&mut literal)));
                    }
                    let mut path = String::new();
                    loop {
                        match chars.next() {
                            Some('}') => break,
                            Some(c) if c.is_ascii_alphanumeric() || c == '_' || c == '.' => {
                                path.push(c)
                            }
                            _ => {
                                return Err(at
                                    .error("E053", "expected a name or field path inside '{...}'"))
                            }
                        }
                    }
                    let mut names = path.split('.').map(|p| Name { at, text: p.into() });
                    let first = names.next().unwrap();
                    if first.text.is_empty() {
                        return Err(at.error("E053", "empty interpolation"));
                    }
                    let b = self.find(&first).ok_or_else(|| {
                        at.error("E032", format!("unknown binding '{}'", first.text))
                    })?;
                    let mut v = Expr {
                        at,
                        ty: b.ty.clone(),
                        kind: Kind::Var(first.text),
                    };
                    for field in names {
                        let (ty, kind) = self.field(v, &field)?;
                        v = Expr { at, ty, kind };
                    }
                    if !v.ty.scalar() {
                        return Err(at.error("E050", format!("cannot interpolate {}", v.ty)));
                    }
                    parts.push(v);
                }
                _ => literal.push(c),
            }
        }
        if parts.is_empty() {
            return Ok(Kind::Text(literal));
        }
        if !literal.is_empty() {
            parts.push(lit(literal));
        }
        Ok(Kind::Join(parts))
    }
}
