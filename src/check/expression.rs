use super::*;

pub(super) struct Value {
    pub ty: String,
    pub code: String,
}
fn value(ty: &str, code: String) -> Value {
    Value {
        ty: ty.into(),
        code,
    }
}
fn scalar(at: Pos, ty: &str) -> Result<()> {
    if !SCALARS.contains(&ty) {
        return Err(at.error("E050", format!("cannot format {ty}. Choose a scalar field")));
    }
    Ok(())
}

impl Context<'_> {
    pub(super) fn expect(&self, e: &Expr, ty: &str) -> Result<String> {
        let v = self.expr(e)?;
        same(e.at, ty, &v.ty)?;
        Ok(v.code)
    }
    pub(super) fn expr(&self, e: &Expr) -> Result<Value> {
        let at = e.at;
        let loc = format!("{}, {}", at.line, at.column);
        Ok(match &e.kind {
            Kind::Int(n) => value("Int", format!("({n}i64)")),
            Kind::Float(n) => value("Float", format!("({n:?}f64)")),
            Kind::Bool(b) => value("Bool", b.to_string()),
            Kind::Text(text) => self.interpolate(at, text)?,
            Kind::Var(name) => self.variable(name)?,
            Kind::Field(base, field) => self.field(self.expr(base)?, field)?,
            Kind::Call(name, args) => self.call(name, args)?,
            Kind::Unary(op, rhs) => {
                let v = self.expr(rhs)?;
                match (op.as_str(), v.ty.as_str()) {
                    ("-", "Int") => {
                        value("Int", format!("integer(({}).checked_neg(), {loc})", v.code))
                    }
                    ("-", "Float") | ("!", "Bool") => value(&v.ty, format!("({op}({}))", v.code)),
                    _ => return Err(at.error("E051", format!("cannot apply {op} to {}", v.ty))),
                }
            }
            Kind::Binary(lhs, op, rhs) => {
                let left = self.expr(lhs)?;
                let right = self.expr(rhs)?;
                same(rhs.at, &left.ty, &right.ty)?;
                let ty = left.ty.as_str();
                let (l, r) = (&left.code, &right.code);
                match (op.as_str(), ty) {
                    ("==" | "!=", t) if t != "Unit" => value("Bool", format!("({l} {op} {r})")),
                    ("&&" | "||", "Bool")
                    | ("<" | ">" | "<=" | ">=", "Int" | "Float" | "String") => {
                        value("Bool", format!("({l} {op} {r})"))
                    }
                    ("+", "String") => value("String", format!("({l} + &({r}))")),
                    ("+" | "-" | "*" | "/" | "%", "Float") => {
                        value("Float", format!("({l} {op} {r})"))
                    }
                    ("+" | "-" | "*" | "/" | "%", "Int") => {
                        let method = match op.as_str() {
                            "+" => "add",
                            "-" => "sub",
                            "*" => "mul",
                            "/" => "div",
                            _ => "rem",
                        };
                        value(
                            "Int",
                            format!("integer(({l}).checked_{method}({r}), {loc})"),
                        )
                    }
                    _ => {
                        return Err(
                            at.error("E051", format!("operator '{op}' is unavailable on {ty}"))
                        )
                    }
                }
            }
        })
    }
    fn variable(&self, name: &Name) -> Result<Value> {
        let b = self.lookup(name)?;
        Ok(value(&b.ty, format!("v_{}.clone()", name.text)))
    }
    fn field(&self, base: Value, field: &Name) -> Result<Value> {
        let ty = record(self.module, &base.ty)
            .and_then(|fields| fields.iter().find(|(n, _)| n.text == field.text))
            .ok_or_else(|| {
                field
                    .at
                    .error("E052", format!("{} has no field '{}'", base.ty, field.text))
            })?;
        Ok(value(
            &ty.1.text,
            format!("({}).field_{}", base.code, field.text),
        ))
    }

    // Only simple paths are allowed. No user-supplied text becomes a Rust format string.
    fn interpolate(&self, at: Pos, s: &str) -> Result<Value> {
        let mut chars = s.chars().peekable();
        let mut literal = String::new();
        let mut parts = Vec::new();
        while let Some(c) = chars.next() {
            match c {
                '{' | '}' if chars.peek() == Some(&c) => {
                    chars.next();
                    literal.push(c);
                }
                '}' => return Err(at.error("E053", "unmatched '}'. Use '}}' for a literal brace")),
                '{' => {
                    if !literal.is_empty() {
                        parts.push(format!("{literal:?}"));
                        literal.clear();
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
                    let mut v = self.variable(&first)?;
                    for field in names {
                        v = self.field(v, &field)?;
                    }
                    scalar(at, &v.ty)?;
                    parts.push(v.code);
                }
                _ => literal.push(c),
            }
        }
        if parts.is_empty() {
            return Ok(value("String", format!("String::from({literal:?})")));
        }
        if !literal.is_empty() {
            parts.push(format!("{literal:?}"));
        }
        Ok(value(
            "String",
            format!(
                "format!({:?}, {})",
                "{}".repeat(parts.len()),
                parts.join(", ")
            ),
        ))
    }

    fn call(&self, callee: &Name, args: &[(Option<Name>, Expr)]) -> Result<Value> {
        let at = callee.at;
        let name = callee.text.as_str();
        let arity = |wanted: usize| {
            if wanted == args.len() {
                Ok(())
            } else {
                Err(at.error(
                    "E054",
                    format!("{name} expects {wanted} argument(s), found {}", args.len()),
                ))
            }
        };
        if let Some(fields) = record(self.module, name) {
            arity(fields.len())?;
            let mut seen = HashSet::new();
            let mut code = Vec::new();
            for (label, e) in args {
                let field = label
                    .as_ref()
                    .ok_or_else(|| e.at.error("E055", "record fields need names"))?;
                unique(&mut seen, field)?;
                let (_, ty) = fields
                    .iter()
                    .find(|(n, _)| n.text == field.text)
                    .ok_or_else(|| {
                        field
                            .at
                            .error("E052", format!("{name} has no field '{}'", field.text))
                    })?;
                code.push(format!(
                    "field_{}: {}",
                    field.text,
                    self.expect(e, &ty.text)?
                ));
            }
            return Ok(value(
                name,
                format!("Record_{name} {{ {} }}", code.join(", ")),
            ));
        }
        if let Some((Some(label), _)) = args.iter().find(|(n, _)| n.is_some()) {
            return Err(label
                .at
                .error("E055", "only record constructors accept named arguments"));
        }
        let loc = format!("{}, {}", at.line, at.column);
        Ok(match name {
            "input" | "now_ms" => {
                arity(0)?;
                if name == "input" {
                    self.effect(callee, "Console")?;
                    value("String", "rt.input()".into())
                } else {
                    self.effect(callee, "Clock")?;
                    value("Int", "rt.now_ms()".into())
                }
            }
            "print" | "str" => {
                arity(1)?;
                if name == "print" {
                    self.effect(callee, "Console")?;
                }
                let v = self.expr(&args[0].1)?;
                scalar(args[0].1.at, &v.ty)?;
                let formatted = format!("({}).to_string()", v.code);
                if name == "print" {
                    value("Unit", format!("rt.output({formatted})"))
                } else {
                    value("String", formatted)
                }
            }
            "len" => {
                arity(1)?;
                let s = self.expect(&args[0].1, "String")?;
                value("Int", format!("(({s}).chars().count() as i64)"))
            }
            "assert" => {
                arity(1)?;
                let cond = self.expect(&args[0].1, "Bool")?;
                value("Unit", format!("check({cond}, {loc})"))
            }
            "assert_eq" => {
                arity(2)?;
                let left = self.expr(&args[0].1)?;
                if left.ty == "Unit" {
                    return Err(at.error("E030", "cannot compare Unit values"));
                }
                let right = self.expect(&args[1].1, &left.ty)?;
                value("Unit", format!("check_eq({}, {right}, {loc})", left.code))
            }
            _ => {
                let f = self
                    .module
                    .functions
                    .iter()
                    .find(|f| f.name.text == name)
                    .ok_or_else(|| {
                        at.error("E056", format!("unknown function or record '{name}'"))
                    })?;
                arity(f.params.len())?;
                for effect in &f.effects {
                    self.effect(callee, &effect.text)?;
                }
                let mut inputs = vec![String::from("rt")];
                for ((_, arg), (_, ty)) in args.iter().zip(&f.params) {
                    inputs.push(self.expect(arg, &ty.text)?);
                }
                value(
                    result_type(f),
                    format!("function_{name}({})", inputs.join(", ")),
                )
            }
        })
    }
}
