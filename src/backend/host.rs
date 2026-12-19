//! Lower checked expressions to sequenced C11 statements. Every live value,
//! including a partially evaluated call, lives in a slot visible to the GC.
use crate::{ir::*, Result, Target};
use std::collections::BTreeMap;
use std::fmt::Write;

pub(crate) fn emit(p: &Program, target: Target) -> Result<String> {
    let mut code = String::from(include_str!("host/values.h"));
    code.push_str(include_str!("host/text.h"));
    let mut body = String::new();
    let mut features = Features::default();
    for (i, f) in p.functions.iter().enumerate() {
        if f.foreign.is_some() {
            return Err(f.at.error(
                "E100",
                "C declarations require --target object or native --link",
            ));
        }
        for effect in &f.sig.effects {
            if !matches!(
                effect,
                Effect::Console | Effect::FileRead | Effect::FileWrite
            ) {
                return Err(f
                    .at
                    .error("E101", format!("{} requires --target rust", effect.name())));
            }
        }
        let n = f.sig.params.len();
        let params = if n == 0 {
            "void".into()
        } else {
            (0..n)
                .map(|j| format!("V p{j}"))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let signature = format!("static V fn{i}({params})");
        writeln!(code, "{signature};").unwrap();
        let mut cx = Emitter::new(p, &mut features);
        for (j, (name, ty)) in f.sig.params.iter().enumerate() {
            cx.managed |= managed(ty);
            let v = cx.alloc();
            cx.names.push((name, v));
            writeln!(cx.out, "SLOT({v}) = p{j};").unwrap();
        }
        cx.block(&f.body)?;
        cx.finish(&signature, &mut body);
    }
    let mut main = String::from("int main(int argc, char **argv) {\n  startup(argc, argv);\n");
    if target == Target::Tests {
        for (i, (name, block)) in p.tests.iter().enumerate() {
            let mut cx = Emitter::new(p, &mut features);
            cx.block(block)?;
            cx.finish(&format!("static V test{i}(void)"), &mut body);
            writeln!(
                main,
                "k_print({}); test{i}(); poll_heap();",
                features.literal(&format!("test {name}"))
            )
            .unwrap();
        }
        writeln!(
            main,
            "k_print({});",
            features.literal(&format!("{} passed", p.tests.len()))
        )
        .unwrap();
    } else {
        let id = p
            .functions
            .iter()
            .position(|f| f.sig.name == "main")
            .expect("checked application");
        writeln!(main, "fn{id}();").unwrap();
    }
    if features.casing {
        code.push_str(include_str!("host/case.h"));
        case_table(&mut code);
    }
    if features.json {
        code.push_str(include_str!("host/json.h"));
    }
    if features.files {
        code.push_str(include_str!("host/files.h"));
    } else {
        code.push_str("static void startup(int n, char **args) { init_io(); if(n!=1) die(\"no file grants expected\"); }\n");
    }
    // These immutable strings live for the entire translation unit. They are
    // never linked into the sweep list, so the marker always skips them.
    for (text, id) in features.literals {
        writeln!(
            code,
            "static Object lit{id} = {{.len={}, .tag=\"{}\", .marked=true}};",
            text.len(),
            escaped(text.as_bytes())
        )
        .unwrap();
    }
    code.push_str(&body);
    code.push_str(&main);
    code.push_str("  shutdown_heap();\n  return 0;\n}\n");
    Ok(code)
}

// Use the compiler's Unicode version, independent of the user's C locale.
fn case_table(code: &mut String) {
    for upper in [false, true] {
        let name = if upper { "upper" } else { "lower" };
        writeln!(code, "static const Case {name}[] = {{").unwrap();
        for c in (128..=0x10ffff).filter_map(char::from_u32) {
            let mut buf = [0u8; 12];
            let mut n = 0;
            let mut push = |v: char| n += v.encode_utf8(&mut buf[n..]).len();
            if upper {
                c.to_uppercase().for_each(&mut push);
            } else {
                c.to_lowercase().for_each(&mut push);
            }
            if buf[..n] != *c.encode_utf8(&mut [0; 4]).as_bytes() {
                writeln!(code, "{{{},\"{}\"}},", c as u32, escaped(&buf[..n])).unwrap();
            }
        }
        writeln!(code,"}};\nstatic V k_text_{name}(V x) {{ return convert(x,{name},sizeof({name})/sizeof(Case),{upper}); }}").unwrap();
    }
}

fn escaped(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("\\{b:03o}")).collect()
}
fn slots(fields: &[usize]) -> String {
    fields
        .iter()
        .map(|i| format!("SLOT({i})"))
        .collect::<Vec<_>>()
        .join(",")
}
fn pack(kind: &str, tag: &str, fields: &[usize]) -> String {
    let values = if fields.is_empty() {
        "NULL".into()
    } else {
        format!("(V[]){{{}}}", slots(fields))
    };
    format!(
        "pack({kind},\"{}\",{},{values})",
        escaped(tag.as_bytes()),
        fields.len()
    )
}

#[derive(Default)]
struct Features {
    casing: bool,
    json: bool,
    files: bool,
    literals: BTreeMap<String, usize>,
}

impl Features {
    fn literal(&mut self, text: &str) -> String {
        let next = self.literals.len();
        let id = self.literals.entry(text.to_owned()).or_insert(next);
        format!("(V){{.kind=KG_STRING, .obj=&lit{id}}}")
    }
}

fn managed(ty: &Ty) -> bool {
    !matches!(ty, Ty::Int | Ty::Float | Ty::Bool | Ty::Unit)
}

struct Emitter<'a, 'b> {
    features: &'b mut Features,
    managed: bool,
    program: &'a Program,
    out: String,
    names: Vec<(&'a str, usize)>,
    next: usize,
    peak: usize,
}
impl<'a, 'b> Emitter<'a, 'b> {
    fn new(program: &'a Program, features: &'b mut Features) -> Self {
        Self {
            program,
            features,
            managed: false,
            out: String::new(),
            names: vec![],
            next: 0,
            peak: 1,
        }
    }
    fn finish(self, signature: &str, dst: &mut String) {
        // Only managed functions need contiguous slots for the collector.
        // Named locals let C compilers promote tagged scalars to registers
        // even when a large array of unions would stay on the stack.
        writeln!(dst, "{signature} {{").unwrap();
        if self.managed {
            writeln!(dst, "#define SLOT(i) s[i]\nV s[{}] = {{0}};", self.peak).unwrap();
            writeln!(
                dst,
                "Frame frame = {{roots, s, {}}};\nFrame *const active = &frame;\nroots = active;",
                self.peak
            )
            .unwrap();
        } else {
            dst.push_str("#define SLOT(i) s##i\nFrame *const active = NULL;\n");
            for i in 0..self.peak {
                writeln!(dst, "V s{i} = {{0}};").unwrap();
            }
        }
        writeln!(
            dst,
            "{}\nreturn leave(active, unit());\n#undef SLOT\n}}",
            self.out
        )
        .unwrap();
    }
    fn alloc(&mut self) -> usize {
        let id = self.next;
        self.next += 1;
        self.peak = self.peak.max(self.next);
        id
    }
    fn release(&mut self, mark: usize) {
        // Until the first managed value there are no pointers to clear.
        if self.managed && self.next > mark {
            writeln!(
                self.out,
                "memset(s+{mark}, 0, {}*sizeof(V));",
                self.next - mark
            )
            .unwrap();
        }
        self.next = mark;
    }
    fn var(&self, name: &str) -> usize {
        self.names.iter().rev().find(|(n, _)| *n == name).unwrap().1
    }
    fn field(&self, ty: &Ty, name: &str) -> usize {
        let Ty::Named(n, _) = ty else { unreachable!() };
        let Shape::Record(fields) = &self
            .program
            .types
            .iter()
            .find(|t| &t.name == n)
            .unwrap()
            .shape
        else {
            unreachable!()
        };
        fields.iter().position(|(f, _)| f == name).unwrap()
    }
    fn block(&mut self, b: &'a Block) -> Result<()> {
        let scope = self.names.len();
        let start = self.next;
        for stmt in b {
            let mut mark = self.next;
            match stmt {
                Stmt::Let(n, _, e) => {
                    let d = self.alloc();
                    mark += 1;
                    let v = self.expr(e)?;
                    self.names.push((n, d));
                    writeln!(self.out, "SLOT({d})=SLOT({v});").unwrap();
                }
                Stmt::Set(n, e) => {
                    let d = self.var(n);
                    let v = self.expr(e)?;
                    writeln!(self.out, "SLOT({d})=SLOT({v});").unwrap();
                }
                Stmt::Return(e) => {
                    let v = self.expr(e)?;
                    writeln!(self.out, "return leave(active,SLOT({v}));").unwrap();
                }
                Stmt::Eval(e) => {
                    self.expr(e)?;
                }
                Stmt::If(c, y, n) => {
                    let v = self.expr(c)?;
                    writeln!(self.out, "if (SLOT({v}).i) {{").unwrap();
                    self.block(y)?;
                    self.out.push_str("} else {\n");
                    self.block(n)?;
                    self.out.push_str("}\n");
                }
                Stmt::While(c, b) => {
                    self.out.push_str("for (;;) {\n");
                    let v = self.expr(c)?;
                    writeln!(self.out, "if (!SLOT({v}).i) break;").unwrap();
                    self.release(mark);
                    self.block(b)?;
                    self.out.push_str("if (active) poll_heap();\n}\n");
                }
                Stmt::For(n, first, last, b) => {
                    let a = self.expr(first)?;
                    let d = self.alloc();
                    if let Some(end) = last {
                        let z = self.expr(end)?;
                        writeln!(self.out,"for (int64_t i{d}=SLOT({a}).i; i{d}<SLOT({z}).i; i{d}++) {{\nSLOT({d})=integer(i{d});").unwrap();
                    } else {
                        writeln!(self.out,"for (size_t i{d}=0; i{d}<count(SLOT({a})); i{d}++) {{\nSLOT({d})=item(SLOT({a}),i{d});").unwrap();
                    }
                    self.names.push((n, d));
                    self.block(b)?;
                    self.names.pop();
                    self.out.push_str("if (active) poll_heap();\n}\n");
                }
            }
            self.release(mark);
            self.out.push_str("if (active) poll_heap();\n");
        }
        self.names.truncate(scope);
        self.release(start);
        Ok(())
    }
    fn args(&mut self, args: &'a [Expr]) -> Result<Vec<usize>> {
        args.iter().map(|e| self.expr(e)).collect()
    }
    fn expr(&mut self, e: &'a Expr) -> Result<usize> {
        self.managed |= managed(&e.ty) || matches!(e.kind, Kind::Op(Op::Print, _));
        if let Kind::Op(Op::Standard(s), _) = &e.kind {
            self.features.casing |= matches!(*s, "text_upper" | "text_lower");
            self.features.json |= s.starts_with("json_");
            self.features.files |= s.starts_with("fs_");
        }
        let d = self.alloc();
        let value = match &e.kind {
            Kind::Int(i) => format!("integer((int64_t)UINT64_C({}))", *i as u64),
            Kind::Float(x) => format!("floating({x:?})"),
            Kind::Bool(b) => format!("k_bool({b})"),
            Kind::Text(t) => self.features.literal(t),
            Kind::Var(n) => format!("SLOT({})", self.var(n)),
            Kind::Field(base, n) => {
                format!(
                    "child(SLOT({}),{})",
                    self.expr(base)?,
                    self.field(&base.ty, n)
                )
            }
            Kind::Join(args) => {
                format!(
                    "join_values((V[]){{{}}},{})",
                    slots(&self.args(args)?),
                    args.len()
                )
            }
            // Avoid a transient Some/Ok/Err object when immediately consumed.
            // Evaluate every argument, including the eager fallback, in order.
            Kind::Op(Op::UnwrapOr, args) => {
                let (f, inputs) = match &args[0].kind {
                    Kind::Op(Op::Get, xs) => ("k_get_or", xs.as_slice()),
                    Kind::Op(Op::ParseInt, xs) => ("k_parse_int_or", xs.as_slice()),
                    _ => ("k_unwrap", &args[..1]),
                };
                let mut values = self.args(inputs)?;
                values.push(self.expr(&args[1])?);
                format!("{f}({})", slots(&values))
            }
            Kind::Call(_, _, args) | Kind::Op(_, args) => {
                let f = match &e.kind {
                    Kind::Call(name, ..) => format!(
                        "fn{}",
                        self.program
                            .functions
                            .iter()
                            .position(|f| &f.sig.name == name)
                            .unwrap()
                    ),
                    Kind::Op(op, _) => format!(
                        "k_{}",
                        match op {
                            Op::Print => "print",
                            Op::Input => "input",
                            Op::Len => "len",
                            Op::Str => "str",
                            Op::Assert => "assert",
                            Op::AssertEq => "assert_eq",
                            Op::Get => "get",
                            Op::Set => "set",
                            Op::Push => "push",
                            Op::Put => "put",
                            Op::Remove => "remove",
                            Op::Contains => "contains",
                            Op::Keys => "keys",
                            Op::Values => "values",
                            Op::IsSome => "is_some",
                            Op::IsOk => "is_ok",
                            Op::ParseInt => "parse_int",
                            Op::Trim => "trim",
                            Op::Split => "split",
                            Op::Standard(s)
                                if ["text_", "json_", "math_", "fs_"]
                                    .iter()
                                    .any(|p| s.starts_with(p)) =>
                                s,
                            _ =>
                                return Err(e.at.error(
                                    "E101",
                                    "this runtime operation requires --target rust"
                                )),
                        }
                    ),
                    _ => unreachable!(),
                };
                format!("{f}({})", slots(&self.args(args)?))
            }
            Kind::Record(fields) => {
                let mut values = vec![0; fields.len()];
                for (n, x) in fields {
                    values[self.field(&e.ty, n)] = self.expr(x)?;
                }
                pack("KG_RECORD", "", &values)
            }
            Kind::Variant(tag, args) => pack("KG_VARIANT", tag, &self.args(args)?),
            Kind::Items(args) => pack("KG_SEQ", "", &self.args(args)?),
            Kind::Repeat(v, n) => format!("repeat(SLOT({}),{n})", self.expr(v)?),
            Kind::Map(entries) => {
                writeln!(self.out, "SLOT({d})=aggregate(KG_MAP,0);").unwrap();
                for (k, v) in entries {
                    let key = self.expr(k)?;
                    let val = self.expr(v)?;
                    writeln!(
                        self.out,
                        "SLOT({d})=k_put(SLOT({d}),SLOT({key}),SLOT({val}));"
                    )
                    .unwrap();
                }
                format!("SLOT({d})")
            }
            Kind::Unary(op, v) => {
                let a = self.expr(v)?;
                if op == "!" {
                    format!("k_bool(!SLOT({a}).i)")
                } else if e.ty == Ty::Int {
                    format!("sub(0,SLOT({a}).i)")
                } else {
                    format!("floating(-SLOT({a}).f)")
                }
            }
            Kind::Binary(l, op, r) => {
                let a = self.expr(l)?;
                if op == "&&" || op == "||" {
                    let neg = if op == "||" { "!" } else { "" };
                    writeln!(self.out, "SLOT({d})=SLOT({a}); if ({neg}SLOT({a}).i) {{").unwrap();
                    let b = self.expr(r)?;
                    writeln!(self.out, "SLOT({d})=SLOT({b}); }}").unwrap();
                    format!("SLOT({d})")
                } else {
                    let b = self.expr(r)?;
                    let (x, y) = (format!("SLOT({a})"), format!("SLOT({b})"));
                    match (&e.ty, op.as_str()) {
                        (Ty::Int, op) => {
                            let f = match op {
                                "+" => "add",
                                "-" => "sub",
                                "*" => "mul",
                                "/" => "divide",
                                "%" => "modulo",
                                _ => unreachable!(),
                            };
                            format!("{f}({x}.i,{y}.i)")
                        }
                        (Ty::Float, "%") => format!("floating(fmod({x}.f,{y}.f))"),
                        (Ty::Float, _) => format!("floating({x}.f {op} {y}.f)"),
                        (Ty::Text, _) => format!("concat({x},{y})"),
                        _ if matches!(l.ty, Ty::Int | Ty::Bool) => {
                            format!("k_bool({x}.i {op} {y}.i)")
                        }
                        _ if l.ty == Ty::Float => format!("k_bool({x}.f {op} {y}.f)"),
                        (_, "==") => format!("k_bool(equal({x},{y}))"),
                        (_, "!=") => format!("k_bool(!equal({x},{y}))"),
                        _ => format!("k_bool(compare({x},{y}) {op} 0)"),
                    }
                }
            }
            Kind::Try(x) => {
                let v = self.expr(x)?;
                writeln!(
                    self.out,
                    "if (!success(SLOT({v}))) return leave(active,SLOT({v}));"
                )
                .unwrap();
                format!("child(SLOT({v}),0)")
            }
            Kind::Match(x, arms) => {
                let v = self.expr(x)?;
                writeln!(self.out, "SLOT({d})=unit();").unwrap();
                for (i, arm) in arms.iter().enumerate() {
                    let cond = match &arm.pattern {
                        Pattern::Wildcard => "true".into(),
                        Pattern::Bool(b) => format!("SLOT({v}).i=={b}"),
                        Pattern::Variant(n, _) => {
                            format!("tagged(SLOT({v}),\"{}\")", escaped(n.as_bytes()))
                        }
                    };
                    let prefix = if i == 0 { "" } else { "else " };
                    writeln!(self.out, "{prefix}if ({cond}) {{").unwrap();
                    let (scope, mark) = (self.names.len(), self.next);
                    if let Pattern::Variant(_, names) = &arm.pattern {
                        for (j, name) in names.iter().enumerate() {
                            if name != "_" {
                                let slot = self.alloc();
                                writeln!(self.out, "SLOT({slot})=child(SLOT({v}),{j});").unwrap();
                                self.names.push((name, slot));
                            }
                        }
                    }
                    match &arm.body {
                        ArmBody::Value(val) => {
                            let y = self.expr(val)?;
                            writeln!(self.out, "SLOT({d})=SLOT({y});").unwrap();
                        }
                        ArmBody::Block(b, _) => self.block(b)?,
                    }
                    self.names.truncate(scope);
                    self.release(mark);
                    self.out.push_str("}\n");
                }
                format!("SLOT({d})")
            }
            _ => {
                return Err(e
                    .at
                    .error("E101", "tasks and servers require --target rust"))
            }
        };
        if value != format!("SLOT({d})") {
            writeln!(self.out, "SLOT({d})={value};").unwrap();
        }
        self.release(d + 1);
        Ok(d)
    }
}
