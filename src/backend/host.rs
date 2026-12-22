//! Lower checked expressions to sequenced C11 statements. Every live value,
//! including a partially evaluated call, lives in a slot visible to the GC.
use crate::{ir::*, Result, Target};
use std::collections::BTreeMap;
use std::fmt::Write;

pub(crate) fn emit(p: &Program, target: Target) -> Result<String> {
    let mut declarations = String::new();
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
                Effect::Console | Effect::Clock | Effect::FileRead | Effect::FileWrite
            ) {
                return Err(f
                    .at
                    .error("E101", format!("{} requires --target rust", effect.name())));
            }
        }
        let params = if f.sig.params.is_empty() {
            "void".into()
        } else {
            f.sig
                .params
                .iter()
                .enumerate()
                .map(|(j, (_, ty))| format!("{} p{j}", abi(ty).name))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let result = abi(&f.sig.result);
        let signature = format!("static {} fn{i}({params})", result.name);
        writeln!(declarations, "{signature};").unwrap();
        let mut cx = Emitter::new(p, &mut features, result.field);
        for (j, (name, ty)) in f.sig.params.iter().enumerate() {
            // Parameters are immutable and the caller keeps every argument
            // rooted until this call returns. Only new locals need root slots.
            let v = cx.alloc(false);
            cx.names.push((name, v));
            writeln!(cx.out, "SLOT({v}) = {}(p{j});", abi(ty).wrap).unwrap();
        }
        cx.block(&f.body)?;
        cx.finish(&signature, &mut body);
    }
    let mut main = String::from("int main(int argc, char **argv) {\n  startup(argc, argv);\n");
    if target == Target::Tests {
        for (i, (name, block)) in p.tests.iter().enumerate() {
            let mut cx = Emitter::new(p, &mut features, "");
            cx.block(block)?;
            cx.finish(&format!("static V test{i}(void)"), &mut body);
            writeln!(
                main,
                "k_print_text({}); test{i}(); poll_heap();",
                features.literal(&format!("test {name}"))
            )
            .unwrap();
        }
        writeln!(
            main,
            "k_print_text({});",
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
    // JSON may format a float even if no visible expression has Float type.
    let mut code = String::new();
    if features.json || features.float {
        code.push_str("#define KG_MATH\n");
    }
    // The same generated source works with and without -DKG_TRACE.
    // Avoid system file headers on the ordinary scalar and text paths.
    if features.files {
        code.push_str("#define KG_FILES\n");
    }
    if features.clock {
        code.push_str("#define KG_CLOCK\n");
    }
    if features.text || features.json || target == Target::Tests {
        code.push_str("#define KG_TEXT\n");
    }
    code.push_str(&source!("values.h"));
    code.push_str("#if defined(KG_TEXT) || defined(KG_FILES) || defined(KG_TRACE)\n");
    code.push_str(&source!("text.h"));
    code.push_str("#endif\n");
    code.push_str(&declarations);
    if features.upper || features.lower {
        code.push_str(&source!("case.h"));
        if features.upper {
            code.push_str(&source!("upper.h"));
            case_data(
                &mut code,
                "upper",
                include_bytes!(concat!(env!("OUT_DIR"), "/upper.bin")),
            );
        }
        if features.lower {
            code.push_str(&source!("lower.h"));
            case_data(
                &mut code,
                "lower",
                include_bytes!(concat!(env!("OUT_DIR"), "/lower.bin")),
            );
        }
    }
    if features.json {
        code.push_str(&source!("json.h"));
    }
    code.push_str("#if defined(KG_FILES) || defined(KG_TRACE)\n");
    code.push_str(&source!("files.h"));
    code.push_str("#else\nstatic void startup(int n, char **args) { init_io(); if(n!=1) die(\"no grants expected, use --with-replay to record or replay\"); }\n#endif\n");
    code.push_str(&source!("trace.h"));
    // These immutable strings live for the entire translation unit. They are
    // never linked into the sweep list, so the marker always skips them.
    for (text, id) in features.literals {
        writeln!(
            code,
            "static Object lit{id} = {{.len={}, .chars={}, .tag=\"{}\", .marked=true}};",
            text.len(),
            text.chars().count(),
            escaped(text.as_bytes())
        )
        .unwrap();
    }
    code.push_str(&body);
    code.push_str(&main);
    if features.heap || target == Target::Tests {
        code.push_str("  collect();\n");
    } else {
        // Count the final empty sweep without linking a collector.
        code.push_str("  cycles++;\n");
    }
    code.push_str("  finish_trace(); report_heap();\n  return 0;\n}\n");
    Ok(code)
}

fn case_data(code: &mut String, name: &str, data: &[u8]) {
    let upper = name == "upper";
    writeln!(code, "static const char {name}_bytes[] =").unwrap();
    for chunk in data.chunks(32) {
        writeln!(code, "\"{}\"", escaped(chunk)).unwrap();
    }
    writeln!(code, ";\nstatic V k_text_{name}(V x) {{ return convert(x,{name},sizeof({name})/sizeof(Case),{name}_bytes,{upper}); }}").unwrap();
}

fn escaped(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 4);
    for byte in bytes {
        write!(out, "\\{byte:03o}").unwrap();
    }
    out
}
fn slots(fields: &[usize]) -> String {
    fields
        .iter()
        .map(|i| format!("SLOT({i})"))
        .collect::<Vec<_>>()
        .join(",")
}
fn pack(kind: &str, tag: &str, fields: &[usize]) -> String {
    let values = value_array(fields);
    format!(
        "pack({kind},\"{}\",{},{values})",
        escaped(tag.as_bytes()),
        fields.len()
    )
}
fn value_array(fields: &[usize]) -> String {
    if fields.is_empty() {
        "NULL".into()
    } else {
        format!("(V[]){{{}}}", slots(fields))
    }
}

#[derive(Default)]
struct Features {
    heap: bool,
    text: bool,
    files: bool,
    clock: bool,
    float: bool,
    upper: bool,
    lower: bool,
    json: bool,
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

fn integer_literal(n: i64) -> String {
    format!("(int64_t)UINT64_C({})", n as u64)
}

// A function boundary uses the declared signature. Generic parameters
// stay tagged even when a call supplies a scalar.
struct Abi {
    name: &'static str,
    field: &'static str,
    wrap: &'static str,
}
fn abi(ty: &Ty) -> Abi {
    let (name, field, wrap) = match ty {
        Ty::Int => ("int64_t", ".i", "integer"),
        Ty::Bool => ("bool", ".i", "k_bool"),
        Ty::Float => ("double", ".f", "floating"),
        _ => ("V", "", ""),
    };
    Abi { name, field, wrap }
}

fn integer_op(op: &str) -> &'static str {
    match op {
        "+" => "add",
        "-" => "sub",
        "*" => "mul",
        "/" => "divide",
        "%" => "modulo",
        _ => unreachable!(),
    }
}

// A singleton join can return its input unchanged.
fn fresh_join(value: &Expr) -> bool {
    match &value.kind {
        Kind::Join(parts) => parts.len() >= 2,
        Kind::Op(Op::Standard("text_join"), args) => {
            matches!(&args[0].kind, Kind::Items(parts) if parts.len() >= 2)
        }
        _ => false,
    }
}

struct Emitter<'a, 'b> {
    result_field: &'static str,
    features: &'b mut Features,
    managed: bool,
    program: &'a Program,
    out: String,
    names: Vec<(&'a str, usize)>,
    roots: Vec<bool>,
    peak: usize,
    heap_ops: usize,
}
impl<'a, 'b> Emitter<'a, 'b> {
    fn new(program: &'a Program, features: &'b mut Features, result_field: &'static str) -> Self {
        Self {
            program,
            result_field,
            features,
            managed: false,
            out: String::new(),
            names: vec![],
            roots: Vec::new(),
            peak: 1,
            heap_ops: 0,
        }
    }
    fn finish(self, signature: &str, dst: &mut String) {
        // Only managed functions need contiguous slots for the collector.
        // Named locals let C compilers promote tagged scalars to registers
        // even when a large array of unions would stay on the stack.
        writeln!(dst, "{signature} {{").unwrap();
        if self.managed {
            self.features.heap = true;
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
            "{}\nreturn leave(active, unit()){};\n#undef SLOT\n}}",
            self.out, self.result_field
        )
        .unwrap();
    }
    fn alloc(&mut self, root: bool) -> usize {
        self.managed |= root;
        self.heap_ops += usize::from(root);
        let id = self.roots.len();
        self.roots.push(root);
        self.peak = self.peak.max(self.roots.len());
        id
    }
    fn release(&mut self, mark: usize) {
        // The marker only follows tagged references. Scalar slots cannot
        // retain objects, and dead references need only lose their tag.
        let expired = &self.roots[mark..];
        if expired.len() > 4 && expired.contains(&true) {
            writeln!(
                self.out,
                "memset(s+{mark}, 0, {}*sizeof(V));",
                expired.len()
            )
            .unwrap();
        } else {
            for (i, root) in expired.iter().enumerate() {
                if *root {
                    writeln!(self.out, "SLOT({}).kind=KG_UNIT;", mark + i).unwrap();
                }
            }
        }
        self.roots.truncate(mark);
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
        let start = self.roots.len();
        for (index, stmt) in b.iter().enumerate() {
            let before = self.heap_ops;
            let mut mark = self.roots.len();
            match stmt {
                Stmt::Let(n, _, e) => {
                    // The expression already owns one fresh slot.
                    let v = self.expr(e)?;
                    self.names.push((n, v));
                    mark += 1;
                }
                Stmt::Set(n, e) => {
                    let d = self.var(n);
                    if !self.update(n, d, e)? {
                        let v = self.expr(e)?;
                        writeln!(self.out, "SLOT({d})=SLOT({v});").unwrap();
                    }
                }
                Stmt::Return(e) => {
                    // A fresh join immediately consumed by a return has no aliases.
                    let v = match (&b[..index], &e.kind) {
                        ([.., Stmt::Let(name, _, value)], Kind::Op(Op::Trim, args))
                            if fresh_join(value)
                                && matches!(&args[0].kind, Kind::Var(n) if n == name) =>
                        {
                            let slot = self.var(name);
                            writeln!(self.out, "SLOT({slot})=trim_text(SLOT({slot}),true);")
                                .unwrap();
                            slot
                        }
                        _ => self.expr(e)?,
                    };
                    writeln!(
                        self.out,
                        "return leave(active,SLOT({v})){};",
                        self.result_field
                    )
                    .unwrap();
                }
                Stmt::Eval(e) => {
                    self.expr(e)?;
                }
                Stmt::If(c, y, n) => {
                    let v = self.expr(c)?;
                    let offsets = adjustment(y)
                        .zip(adjustment(n))
                        .filter(|((a, _), (b, _))| a == b);
                    if let Some(((name, yes), (_, no))) = offsets {
                        // Select the operand first. Only the chosen addition
                        // can overflow, and the condition still runs once.
                        let d = self.var(name);
                        writeln!(
                            self.out,
                            "SLOT({d})=add(SLOT({d}).i,SLOT({v}).i ? {} : {});",
                            integer_literal(yes),
                            integer_literal(no)
                        )
                        .unwrap();
                    } else {
                        writeln!(self.out, "if (SLOT({v}).i) {{").unwrap();
                        self.block(y)?;
                        self.out.push_str("} else {\n");
                        self.block(n)?;
                        self.out.push_str("}\n");
                    }
                }
                Stmt::While(c, b) => {
                    self.out.push_str("for (;;) {\n");
                    let v = self.expr(c)?;
                    writeln!(self.out, "if (!SLOT({v}).i) break;").unwrap();
                    self.release(mark);
                    self.block(b)?;
                    self.out.push_str("if (active) poll_heap();\n}\n");
                }
                Stmt::For(n, first, last, body) => {
                    let prior = b[..index].last();
                    let b = body;
                    let a = self.expr(first)?;
                    let d = self.alloc(last.is_none());
                    if let Some(end) = last {
                        let z = self.expr(end)?;
                        if let (Some(Stmt::Let(name, true, init)), [Stmt::Set(dst, val)]) =
                            (prior, b.as_slice())
                        {
                            if name == dst
                                && n != name
                                && matches!(&init.kind,Kind::Items(items) if items.is_empty())
                                && matches!(&val.kind, Kind::Op(Op::Push,items) if matches!(&items[0].kind, Kind::Var(from) if from==name))
                            {
                                let slot = self.var(name);
                                writeln!(self.out,"SLOT({slot})=prepare_append(SLOT({slot}),SLOT({a}).i,SLOT({z}).i);").unwrap();
                            }
                        }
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
            // Pure scalar statements cannot grow this frame's heap. Loop
            // back edges still poll after dropping body-local roots.
            if self.heap_ops != before {
                self.out.push_str("if (active) poll_heap();\n");
            }
        }
        self.names.truncate(scope);
        self.release(start);
        Ok(())
    }
    // The checked language has no caller-visible mutation inside value
    // operands. Evaluate keys and items first, then check exclusivity. An
    // operand may itself have handed the old value to another function.
    fn update(&mut self, name: &str, dest: usize, e: &'a Expr) -> Result<bool> {
        let (helper, args) = match &e.kind {
            Kind::Op(Op::Push, a) => ("assign_push", a),
            Kind::Op(Op::Put, a) => ("assign_put", a),
            Kind::Op(Op::Remove, a) => ("assign_remove", a),
            Kind::Op(Op::UnwrapOr, a) if matches!(&a[1].kind,Kind::Var(n) if n==name) => {
                let Kind::Op(Op::Set, items) = &a[0].kind else {
                    return Ok(false);
                };
                ("assign_set", items)
            }
            _ => return Ok(false),
        };
        if !matches!(&args[0].kind,Kind::Var(n) if n==name) {
            return Ok(false);
        }
        self.heap_ops += 1;
        if matches!(e.kind, Kind::Op(Op::Put, _)) && self.update_score(name, dest, args)? {
            return Ok(true);
        }
        let tail = slots(&self.args(&args[1..])?);
        writeln!(self.out, "SLOT({dest})={helper}(SLOT({dest}),{tail});").unwrap();
        Ok(true)
    }

    // m = put(m, key, m[key].unwrap_or(default) op delta)
    // Reuse the sorted position only for identical, side-effect-free keys.
    // Calls in default and delta still execute once, in order. Either may
    // publish the old map, so put_at checks exclusivity after both calls.
    fn update_score(&mut self, name: &str, dest: usize, args: &'a [Expr]) -> Result<bool> {
        let Some((default, op, right)) = map_update(name, args) else {
            return Ok(false);
        };
        let key = self.expr(&args[1])?;
        let fallback = self.expr(default)?;
        writeln!(
            self.out,
            "{{ Position pos=locate(SLOT({dest}),SLOT({key}));"
        )
        .unwrap();
        writeln!(
            self.out,
            "int64_t old=pos.found ? child(SLOT({dest}),pos.at+1).i : SLOT({fallback}).i;"
        )
        .unwrap();
        let delta = self.expr(right)?;
        let op = integer_op(op);
        writeln!(
            self.out,
            "SLOT({dest})=put_at(SLOT({dest}),SLOT({key}),{op}(old,SLOT({delta}).i),pos); }}"
        )
        .unwrap();
        Ok(true)
    }

    // A lookup, length or membership check cannot publish its receiver.
    // Only the receiver is borrowed. Keys and fallback values still escape.
    fn inspecting(&mut self, args: &'a [Expr]) -> Result<Vec<usize>> {
        let mut values = vec![self.load(&args[0], true)?];
        values.extend(self.args(&args[1..])?);
        Ok(values)
    }
    fn args(&mut self, args: &'a [Expr]) -> Result<Vec<usize>> {
        args.iter().map(|e| self.expr(e)).collect()
    }
    fn expr(&mut self, e: &'a Expr) -> Result<usize> {
        self.load(e, false)
    }
    fn load(&mut self, e: &'a Expr, inspect: bool) -> Result<usize> {
        self.features.text |= e.ty == Ty::Text;
        self.features.float |= e.ty == Ty::Float;
        if let Kind::Op(Op::Standard(s), _) = &e.kind {
            self.features.files |= s.starts_with("fs_");
            self.features.text |= s.starts_with("text_");
            self.features.upper |= *s == "text_upper";
            self.features.lower |= *s == "text_lower";
            self.features.json |= s.starts_with("json_");
        }
        if inspect {
            if let Kind::Var(n) = &e.kind {
                return Ok(self.var(n));
            }
        }
        let d = self.alloc(managed(&e.ty));
        let value = match &e.kind {
            Kind::Int(i) => format!("integer({})", integer_literal(*i)),
            Kind::Float(x) => format!("floating({x:?})"),
            Kind::Bool(b) => format!("k_bool({b})"),
            Kind::Text(t) => self.features.literal(t),
            // Copies include call arguments, snapshots for iteration,
            // returns, record fields and elements of other collections.
            Kind::Var(n)
                if !inspect && matches!(e.ty, Ty::List(_) | Ty::Map(..) | Ty::Array(..)) =>
            {
                format!("share_collection(SLOT({}))", self.var(n))
            }
            Kind::Var(n) => format!("SLOT({})", self.var(n)),
            Kind::Field(base, n) if matches!(&base.kind, Kind::Record(_)) => {
                // Evaluate every field in source order. Keep the selected
                // value rooted without constructing the containing record.
                let Kind::Record(fields) = &base.kind else {
                    unreachable!()
                };
                for (field, value) in fields {
                    let slot = self.expr(value)?;
                    if field == n {
                        writeln!(self.out, "SLOT({d})=SLOT({slot});").unwrap();
                    }
                    self.release(d + 1);
                }
                format!("SLOT({d})")
            }
            Kind::Op(Op::Trim, args) if fresh_join(&args[0]) => {
                format!("trim_text(SLOT({}),true)", self.expr(&args[0])?)
            }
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
                    Kind::Op(Op::Get, xs) if xs[0].ty.item().is_some() => {
                        ("k_index_or", xs.as_slice())
                    }
                    Kind::Op(Op::Get, xs) => ("k_get_or", xs.as_slice()),
                    Kind::Op(Op::ParseInt, xs) => ("k_parse_int_or", xs.as_slice()),
                    _ => ("k_unwrap", &args[..1]),
                };
                let mut values = self.inspecting(inputs)?;
                values.push(self.expr(&args[1])?);
                format!("{f}({})", slots(&values))
            }
            Kind::Call(name, _, args) => {
                let (id, f) = self
                    .program
                    .functions
                    .iter()
                    .enumerate()
                    .find(|(_, f)| &f.sig.name == name)
                    .unwrap();
                // A scalar result cannot carry an alias out of a call.
                // A copy made inside the callee still retires exclusivity.
                let borrow = !managed(&f.sig.result);
                let values = args
                    .iter()
                    .map(|arg| self.load(arg, borrow))
                    .collect::<Result<Vec<_>>>()?
                    .into_iter()
                    .zip(&f.sig.params)
                    .map(|(slot, (_, ty))| format!("SLOT({slot}){}", abi(ty).field))
                    .collect::<Vec<_>>()
                    .join(",");
                format!("{}(fn{id}({values}))", abi(&f.sig.result).wrap)
            }
            // Keep each part rooted through evaluation of the separator.
            // A list literal used only for join needs no managed container.
            Kind::Op(Op::Standard("text_join"), args)
                if matches!(&args[0].kind, Kind::Items(_)) =>
            {
                let Kind::Items(parts) = &args[0].kind else {
                    unreachable!()
                };
                let values = self.args(parts)?;
                let sep = self.expr(&args[1])?;
                let items = value_array(&values);
                format!("join_parts({items},{},SLOT({sep}))", values.len())
            }
            Kind::Op(Op::AssertEq, args)
                if matches!(args[0].ty, Ty::Int | Ty::Bool | Ty::Float) =>
            {
                let left = self.expr(&args[0])?;
                let right = self.expr(&args[1])?;
                let field = abi(&args[0].ty).field;
                format!("k_assert(k_bool(SLOT({left}){field}==SLOT({right}){field}))")
            }
            Kind::Op(op, args) => {
                let f = match op {
                    Op::Print => match args[0].ty {
                        Ty::Int => "print_int",
                        Ty::Bool => "print_bool",
                        Ty::Text => "print_text",
                        Ty::Float => {
                            // Formatting a float may allocate a temporary.
                            self.managed = true;
                            self.heap_ops += 1;
                            self.features.text = true;
                            "print_float"
                        }
                        _ => unreachable!("checked print operand"),
                    },
                    Op::Input => "input",
                    Op::Clock => {
                        self.features.clock = true;
                        "clock"
                    }
                    Op::Len if args[0].ty == Ty::Text => "len",
                    Op::Len => "count",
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
                    Op::Split if matches!(&args[1].kind, Kind::Text(sep) if !sep.is_empty()) => {
                        "split_nonempty"
                    }
                    Op::Split => "split",
                    Op::Standard("text_replace")
                        if matches!(
                            (&args[1].kind, &args[2].kind),
                            (Kind::Text(from), Kind::Text(to)) if !from.is_empty() && from.len() == to.len()
                        ) =>
                    {
                        "replace_fixed"
                    }
                    Op::Standard(s)
                        if ["text_", "json_", "math_", "fs_"]
                            .iter()
                            .any(|p| s.starts_with(p)) =>
                    {
                        s
                    }
                    _ => {
                        return Err(e
                            .at
                            .error("E101", "this runtime operation requires --target rust"))
                    }
                };
                let operands =
                    if matches!(op, Op::Len | Op::Get | Op::Contains | Op::Keys | Op::Values) {
                        self.inspecting(args)?
                    } else {
                        self.args(args)?
                    };
                if matches!(op, Op::Print | Op::Input | Op::Clock) || f.starts_with("fs_") {
                    writeln!(self.out, "KG_SITE({},{});", e.at.line, e.at.column).unwrap();
                }
                format!("k_{f}({})", slots(&operands))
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
                writeln!(self.out, "SLOT({d})=map_builder({});", entries.len()).unwrap();
                for (k, v) in entries {
                    let key = self.expr(k)?;
                    let val = self.expr(v)?;
                    writeln!(
                        self.out,
                        "SLOT({d})=assign_put(SLOT({d}),SLOT({key}),SLOT({val}));"
                    )
                    .unwrap();
                }
                format!("share_collection(SLOT({d}))")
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
                            let f = integer_op(op);
                            format!("{f}({x}.i,{y}.i)")
                        }
                        (Ty::Float, "%") => format!("floating(fmod({x}.f,{y}.f))"),
                        (Ty::Float, _) => format!("floating({x}.f {op} {y}.f)"),
                        (Ty::Text, _) => format!("concat({x},{y})"),
                        _ if matches!(l.ty, Ty::Int | Ty::Bool) => {
                            format!("k_bool({x}.i {op} {y}.i)")
                        }
                        _ if l.ty == Ty::Float => format!("k_bool({x}.f {op} {y}.f)"),
                        (_, "==") if l.ty == Ty::Text => format!("k_bool(same_text({x},{y}))"),
                        (_, "!=") if l.ty == Ty::Text => format!("k_bool(!same_text({x},{y}))"),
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
                    let (scope, mark) = (self.names.len(), self.roots.len());
                    if let Pattern::Variant(_, names) = &arm.pattern {
                        for (j, name) in names.iter().enumerate() {
                            if name != "_" {
                                let slot = self.alloc(true);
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
