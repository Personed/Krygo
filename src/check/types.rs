use super::*;

pub(super) type Subst = HashMap<Generic, Ty>;

const BUILTIN_COUNT: usize = 7;
fn builtin_types() -> [Data; BUILTIN_COUNT] {
    let json = || Ty::Named("Json".into(), vec![]);
    let headers = || Ty::Map(Box::new(Ty::Text), Box::new(Ty::Text));
    let param = |n: &str| Ty::Param(n.into());
    [
        Data {
            name: "Option".into(),
            params: vec!["T".into()],
            shape: Shape::Enum(vec![
                ("Some".into(), vec![param("T")]),
                ("None".into(), vec![]),
            ]),
        },
        Data {
            name: "Result".into(),
            params: vec!["T".into(), "E".into()],
            shape: Shape::Enum(vec![
                ("Ok".into(), vec![param("T")]),
                ("Err".into(), vec![param("E")]),
            ]),
        },
        Data {
            name: "Json".into(),
            params: vec![],
            shape: Shape::Enum(vec![
                ("Null".into(), vec![]),
                ("Bool".into(), vec![Ty::Bool]),
                ("Int".into(), vec![Ty::Int]),
                ("Float".into(), vec![Ty::Float]),
                ("String".into(), vec![Ty::Text]),
                ("Array".into(), vec![Ty::List(Box::new(json()))]),
                (
                    "Object".into(),
                    vec![Ty::Map(Box::new(Ty::Text), Box::new(json()))],
                ),
            ]),
        },
        Data {
            name: "HttpResponse".into(),
            params: vec![],
            shape: Shape::Record(vec![("status".into(), Ty::Int), ("body".into(), Ty::Text)]),
        },
        Data {
            name: "Task".into(),
            params: vec!["T".into()],
            shape: Shape::Opaque,
        },
        Data {
            name: "HttpRequest".into(),
            params: vec![],
            shape: Shape::Record(vec![
                ("method".into(), Ty::Text),
                ("path".into(), Ty::Text),
                ("query".into(), Ty::Text),
                ("headers".into(), headers()),
                ("body".into(), Ty::Text),
            ]),
        },
        Data {
            name: "HttpReply".into(),
            params: vec![],
            shape: Shape::Record(vec![
                ("status".into(), Ty::Int),
                ("headers".into(), headers()),
                ("body".into(), Ty::Text),
            ]),
        },
    ]
}
const CORE: &[&str] = &[
    "Int",
    "Float",
    "Bool",
    "String",
    "Unit",
    "Array",
    "List",
    "Map",
    "Option",
    "Result",
    "Json",
    "HttpResponse",
    "HttpRequest",
    "HttpReply",
    "Task",
];

pub(crate) struct Symbols {
    pub data: Vec<Data>,
    pub functions: Vec<Signature>,
    pub access: crate::project::Access,
}
fn generic(p: &ast::Generic) -> Generic {
    Generic {
        name: p.name.text.clone(),
        key: p.key,
    }
}
impl Symbols {
    pub fn function(&self, symbol: &str) -> Option<&Signature> {
        self.functions.get(self.access.function(symbol)?)
    }

    pub fn data(&self, name: &str) -> Option<&Data> {
        self.data.iter().find(|d| d.name == name)
    }
    fn params(&self, names: &[ast::Generic]) -> Result<Vec<Generic>> {
        let mut seen = HashSet::new();
        for g in names {
            let name = &g.name;
            unique(&mut seen, name)?;
            let visible = self.access.resolve(name.at, &name.text).ok();
            if CORE.contains(&name.text.as_str())
                || visible.as_deref().and_then(|s| self.data(s)).is_some()
            {
                return Err(name
                    .at
                    .error("E060", "type parameter shadows an existing type"));
            }
        }
        Ok(names.iter().map(generic).collect())
    }
    pub fn resolve(&self, spec: &ast::Spec, generics: &[Generic]) -> Result<Ty> {
        // No argument, namespace rewrite or access check is needed for
        // a primitive with no declaration of the same name in the graph.
        if spec.args.is_empty() {
            let primitive = match spec.name.text.as_str() {
                "Int" => Some(Ty::Int),
                "Float" => Some(Ty::Float),
                "String" => Some(Ty::Text),
                "Bool" => Some(Ty::Bool),
                _ => None,
            };
            if let Some(ty) = primitive {
                if !self.access.declares(&spec.name.text) {
                    return Ok(ty);
                }
            }
        }
        let at = spec.name.at;
        let parameter = generics.iter().find(|p| p.name == spec.name.text);
        let resolved = if parameter.is_some() {
            spec.name.text.clone()
        } else {
            self.access.resolve(at, &spec.name.text)?
        };
        let name = resolved.as_str();
        let mut args = spec
            .args
            .iter()
            .map(|s| self.resolve(s, generics))
            .collect::<Result<Vec<_>>>()?;
        if name == "Unit" {
            return Err(at.error("E021", "Unit is only a function result"));
        }
        let expected = match name {
            "List" | "Array" => 1,
            "Map" => 2,
            "String" | "Int" | "Bool" | "Float" => 0,
            _ if parameter.is_some() => 0,
            _ => {
                self.access.check(at, name)?;
                self.data(name)
                    .ok_or_else(|| at.error("E021", format!("unknown value type '{name}'")))?
                    .params
                    .len()
            }
        };
        if args.len() != expected {
            return Err(at.error(
                "E060",
                format!(
                    "{name} expects {expected} type argument(s), found {}",
                    args.len()
                ),
            ));
        }
        Ok(match name {
            "Int" => Ty::Int,
            "Float" => Ty::Float,
            "Bool" => Ty::Bool,
            "String" => Ty::Text,
            "List" => Ty::List(Box::new(args.remove(0))),
            "Array" => Ty::Array(
                Box::new(args.remove(0)),
                spec.size
                    .ok_or_else(|| at.error("E017", "Array requires a fixed length"))?,
            ),
            "Map" => {
                map_key(at, &args[0])?;
                Ty::Map(Box::new(args.remove(0)), Box::new(args.remove(0)))
            }
            _ => {
                if let Some(p) = parameter {
                    Ty::Param(p.clone())
                } else {
                    for (param, t) in self.data(name).unwrap().params.iter().zip(&args) {
                        if param.key {
                            map_key(at, t)?;
                        }
                    }
                    Ty::Named(name.into(), args)
                }
            }
        })
    }
    fn fields(&self, fields: &ast::Fields, params: &[Generic]) -> Result<Vec<(String, Ty)>> {
        // A single parameter cannot duplicate another name.
        if let [(name, spec)] = fields.as_slice() {
            return Ok(vec![(name.text.clone(), self.resolve(spec, params)?)]);
        }
        let mut seen = HashSet::with_capacity(fields.len());
        fields
            .iter()
            .map(|(name, spec)| {
                unique(&mut seen, name)?;
                Ok((name.text.clone(), self.resolve(spec, params)?))
            })
            .collect()
    }
    pub fn collect(
        m: &ast::Module,
        access: crate::project::Access,
        target: Target,
    ) -> Result<Self> {
        let mut table = Symbols {
            data: builtin_types().into(),
            functions: Vec::with_capacity(m.functions.len()),
            access,
        };
        let mut names: HashSet<&str> = CORE.iter().chain(BUILTINS).copied().collect();
        names.reserve(m.data.len() + m.functions.len());
        for d in &m.data {
            if d.name.text == "main" {
                return Err(d
                    .name
                    .at
                    .error("E020", "main is reserved for the entry function"));
            }
            unique(&mut names, &d.name)?;
            table.data.push(Data {
                name: d.name.text.clone(),
                params: d.params.iter().map(generic).collect(),
                shape: Shape::Record(vec![]),
            });
        }
        for (index, d) in m.data.iter().enumerate() {
            let params = table.params(&d.params)?;
            let shape = match &d.body {
                ast::Definition::Record(fields) => Shape::Record(table.fields(fields, &params)?),
                ast::Definition::Enum(variants) => {
                    let mut seen = HashSet::new();
                    let mut tags = Vec::new();
                    for (variant, fields) in variants {
                        unique(&mut seen, variant)?;
                        if variant.text == "_" {
                            return Err(variant
                                .at
                                .error("E061", "'_' is reserved for catch-all patterns"));
                        }
                        let ts = fields
                            .iter()
                            .map(|t| table.resolve(t, &params))
                            .collect::<Result<Vec<_>>>()?;
                        tags.push((variant.text.clone(), ts));
                    }
                    Shape::Enum(tags)
                }
            };
            for param in &d.params {
                let p = &param.name;
                if !members(&shape).iter().any(|t| mentions(t, &p.text)) {
                    return Err(p
                        .at
                        .error("E060", format!("unused type parameter '{}'", p.text)));
                }
            }
            table.data[index + BUILTIN_COUNT].shape = shape;
        }
        table.layouts(m)?;
        let mut entry = false;
        for f in &m.functions {
            unique(&mut names, &f.name)?;
            let generics = table.params(&f.generics)?;
            let params = table.fields(&f.params, &generics)?;
            let result = match &f.result {
                Some(t) if t.name.text != "Unit" || !t.args.is_empty() => {
                    table.resolve(t, &generics)?
                }
                _ => Ty::Unit,
            };
            let mut effects = vec![];
            let mut seen = HashSet::new();
            for e in &f.effects {
                unique(&mut seen, e)?;
                effects.push(match e.text.as_str() {
                    "Clock" => Effect::Clock,
                    "Env" => Effect::Env,
                    "Console" => Effect::Console,
                    "FileRead" => Effect::FileRead,
                    "FileWrite" => Effect::FileWrite,
                    "Network" => Effect::Network,
                    "Listen" => Effect::Listen,
                    "Foreign" => Effect::Foreign,
                    _ => {
                        return Err(e.at.error(
                            "E023",
                            format!(
                                "unknown effect '{}', expected Console, Clock, Env, FileRead, FileWrite, Network, Listen or Foreign",
                                e.text
                            ),
                        ))
                    }
                });
            }
            if f.foreign.is_some()
                && (effects != [Effect::Foreign]
                    || !generics.is_empty()
                    || params.len() > 6
                    || params.iter().any(|(_, t)| *t != Ty::Int)
                    || !matches!(result, Ty::Int | Ty::Unit)
                    || f.name.text == "main")
            {
                return Err(f.name.at.error("E100", "extern \"C\" requires uses Foreign, zero to six Int parameters, an Int or Unit result and no type parameters or main"));
            }
            if f.name.text == "main" {
                entry = true;
                if f.name.at.file != 0
                    || !generics.is_empty()
                    || !params.is_empty()
                    || result != Ty::Unit
                {
                    return Err(f.name.at.error(
                        "E024",
                        "main belongs in the root, takes no arguments and returns Unit",
                    ));
                }
            }
            table.functions.push(Signature {
                name: f.name.text.clone(),
                generics,
                params,
                result,
                effects,
            });
        }
        let mut tests = HashSet::new();
        for (name, _) in &m.tests {
            unique(&mut tests, name)?;
        }
        if !entry && target == Target::Application {
            return Err(START.error("E024", "missing entry point fn main()"));
        }
        if m.tests.is_empty() && target == Target::Tests {
            return Err(START.error("E025", "no tests in this file"));
        }
        Ok(table)
    }
    // Resolve a finite layout for every record and enum. Collections with heap
    // storage break size cycles, but arrays and value payloads do not.
    fn layouts(&self, m: &ast::Module) -> Result<()> {
        fn ready(t: &Ty, done: &HashSet<&str>) -> bool {
            match t {
                Ty::Named(name, ts) => {
                    done.contains(name.as_str()) && ts.iter().all(|a| ready(a, done))
                }
                Ty::Array(t, _) => ready(t, done),
                _ => true,
            }
        }
        let mut done: HashSet<&str> = self
            .data
            .iter()
            .take(BUILTIN_COUNT)
            .map(|d| d.name.as_str())
            .collect();
        let mut pending: Vec<_> = self.data.iter().skip(BUILTIN_COUNT).collect();
        while !pending.is_empty() {
            let prev = pending.len();
            pending.retain(|d| {
                if members(&d.shape).iter().all(|t| ready(t, &done)) {
                    done.insert(&d.name);
                    false
                } else {
                    true
                }
            });
            if prev == pending.len() {
                let name = &m
                    .data
                    .iter()
                    .find(|d| d.name.text == pending[0].name)
                    .unwrap()
                    .name;
                return Err(name.at.error(
                    "E022",
                    format!("{} depends on a type with no finite size", name.text),
                ));
            }
        }
        Ok(())
    }
}

fn members(shape: &Shape) -> Vec<&Ty> {
    match shape {
        Shape::Opaque => vec![],
        Shape::Record(fields) => fields.iter().map(|(_, t)| t).collect(),
        Shape::Enum(tags) => tags.iter().flat_map(|(_, ts)| ts).collect(),
    }
}
fn mentions(ty: &Ty, name: &str) -> bool {
    match ty {
        Ty::Param(n) => n.name == name,
        Ty::List(t) | Ty::Array(t, _) => mentions(t, name),
        Ty::Map(k, v) => mentions(k, name) || mentions(v, name),
        Ty::Named(_, ts) => ts.iter().any(|t| mentions(t, name)),
        _ => false,
    }
}

pub(super) fn map_key(at: Pos, t: &Ty) -> Result<()> {
    if matches!(
        t,
        Ty::Int | Ty::Bool | Ty::Text | Ty::Param(Generic { key: true, .. })
    ) {
        Ok(())
    } else {
        Err(at.error(
            "E062",
            format!("expected Int, Bool, String or a parameter bounded by Key, found {t}"),
        ))
    }
}

// None means that at least one parameter has no binding yet.
pub(super) fn substitute(t: &Ty, bindings: &Subst) -> Option<Ty> {
    Some(match t {
        Ty::Param(p) => bindings.get(p)?.clone(),
        Ty::List(t) => Ty::List(Box::new(substitute(t, bindings)?)),
        Ty::Array(t, n) => Ty::Array(Box::new(substitute(t, bindings)?), *n),
        Ty::Map(k, v) => Ty::Map(
            Box::new(substitute(k, bindings)?),
            Box::new(substitute(v, bindings)?),
        ),
        Ty::Named(n, ts) => Ty::Named(
            n.clone(),
            ts.iter()
                .map(|t| substitute(t, bindings))
                .collect::<Option<_>>()?,
        ),
        _ => t.clone(),
    })
}
pub(super) fn infer(at: Pos, pattern: &Ty, actual: &Ty, bindings: &mut Subst) -> Result<()> {
    match (pattern, actual) {
        (Ty::Param(p), t) => {
            if p.key {
                map_key(at, t)?;
            }
            if let Some(bound) = bindings.get(p) {
                same(at, bound, t)
            } else {
                bindings.insert(p.clone(), t.clone());
                Ok(())
            }
        }
        (Ty::Named(a, args), Ty::Named(b, values)) if a == b && args.len() == values.len() => {
            for (t, v) in args.iter().zip(values) {
                infer(at, t, v, bindings)?;
            }
            Ok(())
        }
        (Ty::List(a), Ty::List(b)) => infer(at, a, b, bindings),
        (Ty::Array(a, n), Ty::Array(b, m)) if n == m => infer(at, a, b, bindings),
        (Ty::Map(a, x), Ty::Map(b, y)) => {
            infer(at, a, b, bindings)?;
            infer(at, x, y, bindings)
        }
        _ => same(at, pattern, actual),
    }
}
