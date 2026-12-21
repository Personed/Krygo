use crate::{
    ast::*,
    lex::{Tag, Token},
    Result,
};

pub(crate) fn reserved(word: &str) -> bool {
    matches!(
        word,
        "fn" | "uses"
            | "let"
            | "var"
            | "if"
            | "else"
            | "while"
            | "for"
            | "in"
            | "return"
            | "true"
            | "false"
            | "struct"
            | "test"
            | "enum"
            | "match"
            | "import"
            | "pub"
            | "extern"
    )
}

// A cache hit requires one parser-confirmed block with no tokens after
// its closing brace. A comment swallowing a boundary forces discovery.
pub(crate) fn isolated_body(tokens: Vec<Token>) -> Option<Block> {
    let mut p = Parser {
        layout: None,
        tokens,
        i: 0,
        depth: 0,
    };
    let b = p.block().ok()?;
    (p.here().tag == Tag::End && p.tokens[p.i - 1].offset + 1 == p.here().offset).then_some(b)
}

pub fn module(tokens: Vec<Token>) -> Result<Module> {
    parse(tokens, None, None)
}

// Formatting uses the same parse as compilation. Only the formatter allocates
// a parallel table of token roles (e.g. generic '<' versus comparison '<').
#[derive(Clone, Copy, Default)]
pub(crate) struct Layout {
    pub line: bool,
    pub section: bool,
    pub block: bool,
    pub record: bool,
    pub angle: bool,
    pub unary: bool,
    pub index: bool,
}

pub(crate) fn layout(tokens: &[Token]) -> Result<Vec<Layout>> {
    let mut marks = vec![Layout::default(); tokens.len()];
    parse(tokens.to_vec(), Some(&mut marks), None)?;
    Ok(marks)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Span {
    pub declaration: usize,
    pub start: usize,
    pub end: usize,
}

pub(crate) fn parse(
    tokens: Vec<Token>,
    layout: Option<&mut [Layout]>,
    mut bodies: Option<&mut Vec<Span>>,
) -> Result<Module> {
    let mut p = Parser {
        layout,
        tokens,
        i: 0,
        depth: 0,
    };
    let mut module = Module::default();
    // Avoid repeated moves of large Function values in declaration-heavy files.
    module.functions.reserve((p.tokens.len() / 12).min(2048));
    while p.here().tag != Tag::End {
        let import = p.is("import");
        p.mark(|m| {
            m.line = true;
            m.section = !import
        });
        if p.take("import") {
            let path = p.path()?;
            let alias = if p.take("as") { Some(p.name()?) } else { None };
            module.imports.push(Import { path, alias });
            p.take(";");
            continue;
        }
        let declaration = p.here().offset;
        let exported = p.take("pub");
        let foreign = p.take("extern");
        if foreign {
            if p.here().tag != Tag::Text || p.here().value != "C" {
                return Err(p.here().at.error("E100", "expected extern \"C\" fn"));
            }
            p.bump();
            p.expect("fn")?;
        }
        if foreign || p.take("fn") {
            let name = p.name()?;
            let generics = p.generics()?;
            p.expect("(")?;
            let params = p.fields(")")?;
            let result = if p.take("->") { Some(p.spec()?) } else { None };
            let mut effects = Vec::new();
            if p.take("uses") {
                loop {
                    effects.push(p.name()?);
                    if !p.take(",") {
                        break;
                    }
                }
            }
            let body = if foreign {
                p.take(";");
                vec![]
            } else {
                p.declaration_body(declaration, &mut bodies)?
            };
            module.functions.push(Function {
                foreign: foreign.then(|| name.text.clone()),
                exported,
                generics,
                name,
                params,
                result,
                effects,
                body,
            });
        } else if p.is("struct") || p.is("enum") {
            let is_enum = p.bump().value == "enum";
            let name = p.name()?;
            let params = p.generics()?;
            p.mark(|m| m.record = true);
            p.expect("{")?;
            let body = if is_enum {
                let mut variants = Vec::new();
                while !p.take("}") {
                    let tag = p.name()?;
                    let mut ts = vec![];
                    if p.take("(") {
                        while !p.take(")") {
                            ts.push(p.spec()?);
                            if !p.take(",") {
                                p.expect(")")?;
                                break;
                            }
                        }
                    }
                    variants.push((tag, ts));
                    if !p.take(",") {
                        p.expect("}")?;
                        break;
                    }
                }
                if variants.is_empty() {
                    return Err(name.at.error("E016", "enum needs at least one variant"));
                }
                Definition::Enum(variants)
            } else {
                Definition::Record(p.fields("}")?)
            };
            module.data.push(Data {
                exported,
                name,
                params,
                body,
            });
        } else if !exported && p.take("test") {
            if p.here().tag != Tag::Text || p.here().value.trim().is_empty() {
                return Err(p
                    .here()
                    .at
                    .error("E010", "expected a nonempty test name in quotes"));
            }
            let t = p.bump();
            module.tests.push((
                Name {
                    at: t.at,
                    text: t.value.into_owned(),
                },
                p.declaration_body(declaration, &mut bodies)?,
            ));
        } else {
            return Err(p.here().at.error(
                "E010",
                "expected import, fn, struct, enum or test at module scope",
            ));
        }
    }
    Ok(module)
}

struct Parser<'a> {
    layout: Option<&'a mut [Layout]>,
    tokens: Vec<Token<'a>>,
    i: usize,
    depth: usize,
}

impl<'a> Parser<'a> {
    fn mark(&mut self, f: impl FnOnce(&mut Layout)) {
        if let Some(items) = self.layout.as_mut() {
            f(&mut items[self.i])
        }
    }
    #[inline(always)]
    fn here(&self) -> &Token<'a> {
        &self.tokens[self.i]
    }
    fn bump(&mut self) -> Token<'a> {
        let token = &mut self.tokens[self.i];
        if token.tag != Tag::End {
            self.i += 1;
        }
        Token {
            at: token.at,
            tag: token.tag,
            offset: token.offset,
            value: std::mem::take(&mut token.value),
        }
    }
    #[inline(always)]
    fn is(&self, text: &str) -> bool {
        let t = self.here();
        matches!(t.tag, Tag::Word | Tag::Symbol) && t.value == text
    }
    #[inline(always)]
    fn take(&mut self, text: &str) -> bool {
        if !self.is(text) {
            return false;
        }
        // is() accepts only a word or symbol. Neither can own text or
        // be the end marker, so there is no token to move or drop here.
        self.i += 1;
        true
    }
    fn expect(&mut self, text: &str) -> Result<()> {
        if self.take(text) {
            Ok(())
        } else {
            Err(self.here().at.error("E011", format!("expected '{text}'")))
        }
    }
    fn looks_named(&self, sep: &str) -> bool {
        self.here().tag == Tag::Word
            && self.tokens[self.i + 1].tag == Tag::Symbol
            && self.tokens[self.i + 1].value == sep
    }
    fn name(&mut self) -> Result<Name> {
        let t = self.here();
        if t.tag != Tag::Word || reserved(&t.value) {
            return Err(t.at.error("E012", "expected an identifier"));
        }
        // A Word always borrows its spelling. Avoid taking and resetting
        // a Cow just to turn this identifier into an owned name.
        let name = Name {
            at: t.at,
            text: t.value.as_ref().to_owned(),
        };
        self.i += 1;
        Ok(name)
    }
    fn fields(&mut self, close: &str) -> Result<Fields> {
        let mut fields = Vec::with_capacity(usize::from(!self.is(close)));
        while !self.take(close) {
            let name = self.name()?;
            self.expect(":")?;
            fields.push((name, self.spec()?));
            if !self.take(",") {
                self.expect(close)?;
                break;
            }
        }
        Ok(fields)
    }
    fn enter(&mut self) -> Result<()> {
        if self.depth >= 64 {
            return Err(self.here().at.error("E013", "nesting limit exceeded"));
        }
        self.depth += 1;
        Ok(())
    }
    // Only outer function and test bodies are independent of callers.
    // Braces in comments, strings, maps and nested blocks are handled by
    // the regular lexer and parser.
    fn declaration_body(
        &mut self,
        declaration: usize,
        spans: &mut Option<&mut Vec<Span>>,
    ) -> Result<Block> {
        let start = self.here().offset;
        let body = self.block()?;
        if let Some(spans) = spans {
            spans.push(Span {
                declaration,
                start,
                end: self.tokens[self.i - 1].offset + 1,
            });
        }
        Ok(body)
    }
    fn block(&mut self) -> Result<Block> {
        self.enter()?;
        self.mark(|m| m.block = true);
        self.expect("{")?;
        let mut stmts = Vec::with_capacity(usize::from(!self.is("}")));
        while !self.take("}") {
            if self.here().tag == Tag::End {
                return Err(self.here().at.error("E011", "expected '}'"));
            }
            self.mark(|m| m.line = true);
            stmts.push(self.statement()?);
            self.take(";");
        }
        self.depth -= 1;
        Ok(stmts)
    }
    fn statement(&mut self) -> Result<Stmt> {
        let at = self.here().at;
        let mutable = self.take("var");
        if mutable || self.take("let") {
            let name = self.name()?;
            let annotation = if self.take(":") {
                Some(self.spec()?)
            } else {
                None
            };
            self.expect("=")?;
            Ok(Stmt::Bind {
                mutable,
                name,
                annotation,
                value: self.expr(0)?,
            })
        } else if self.take("return") {
            Ok(Stmt::Return(at, self.expr(0)?))
        } else if self.take("if") {
            let cond = self.expr(0)?;
            let yes = self.block()?;
            let no = if self.take("else") {
                if self.is("if") {
                    self.enter()?;
                    let nested = self.statement()?;
                    self.depth -= 1;
                    vec![nested]
                } else {
                    self.block()?
                }
            } else {
                vec![]
            };
            Ok(Stmt::If(cond, yes, no))
        } else if self.take("while") {
            Ok(Stmt::While(self.expr(0)?, self.block()?))
        } else if self.take("for") {
            let name = self.name()?;
            self.expect("in")?;
            let start = self.expr(0)?;
            let end = if self.take("..") {
                Some(self.expr(0)?)
            } else {
                None
            };
            Ok(Stmt::For(name, start, end, self.block()?))
        } else if self.looks_named("=") {
            let name = self.name()?;
            self.bump();
            Ok(Stmt::Assign(name, self.expr(0)?))
        } else {
            Ok(Stmt::Do(self.expr(0)?))
        }
    }

    // Precedence climbing. Postfix field access binds tighter than unary operators.
    fn expr(&mut self, min: u8) -> Result<Expr> {
        self.enter()?;
        let mut left = self.atom()?;
        while self.here().tag == Tag::Symbol {
            let priority = match self.here().value.as_ref() {
                "||" => 1,
                "&&" => 2,
                "==" | "!=" => 3,
                "<" | "<=" | ">" | ">=" => 4,
                "+" | "-" => 5,
                "*" | "/" | "%" => 6,
                "." | "[" | "?" => 8,
                _ => break,
            };
            if priority < min {
                break;
            }
            if self.is("[") {
                self.mark(|m| m.index = true)
            }
            let op = self.bump();
            let kind = match op.value.as_ref() {
                "." => {
                    let field = self.name()?;
                    if self.take("(") {
                        let mut args = self.args()?;
                        args.insert(0, (None, left));
                        Kind::Call(field, vec![], args)
                    } else {
                        Kind::Field(Box::new(left), field)
                    }
                }
                "[" => {
                    let index = self.expr(0)?;
                    self.expect("]")?;
                    Kind::Index(Box::new(left), Box::new(index))
                }
                "?" => Kind::Try(Box::new(left)),
                _ => Kind::Binary(
                    Box::new(left),
                    op.value.into_owned(),
                    Box::new(self.expr(priority + 1)?),
                ),
            };
            left = Expr::new(op.at, kind)?;
        }
        self.depth -= 1;
        Ok(left)
    }
    fn atom(&mut self) -> Result<Expr> {
        let at = self.here().at;
        let tag = self.here().tag;
        let kind = match tag {
            Tag::Integer => Kind::Int(
                self.bump()
                    .value
                    .parse()
                    .map_err(|_| at.error("E014", "Int literal exceeds 64 bits"))?,
            ),
            Tag::Decimal => {
                let v = self
                    .bump()
                    .value
                    .parse::<f64>()
                    .map_err(|_| at.error("E014", "invalid Float"))?;
                if !v.is_finite() {
                    return Err(at.error("E014", "Float literal out of range"));
                }
                Kind::Float(v)
            }
            Tag::Text => Kind::Text(self.bump().value.into_owned()),
            _ if self.take("true") => Kind::Bool(true),
            _ if self.take("false") => Kind::Bool(false),
            _ if self.take("(") => {
                let value = self.expr(0)?;
                self.expect(")")?;
                return Ok(value);
            }
            _ if self.is("-") || self.is("!") => {
                self.mark(|m| m.unary = true);
                let op = self.bump().value;
                if op == "-"
                    && self.here().tag == Tag::Integer
                    && self.here().value == "9223372036854775808"
                {
                    self.bump();
                    Kind::Int(i64::MIN)
                } else {
                    Kind::Unary(op.into_owned(), Box::new(self.expr(7)?))
                }
            }
            _ if self.take("[") => {
                let mut items = Vec::new();
                let mut repeat = None;
                while !self.take("]") {
                    items.push(self.expr(0)?);
                    if items.len() == 1 && self.take(";") {
                        repeat = Some(self.size()?);
                        self.expect("]")?;
                        break;
                    }
                    if !self.take(",") {
                        self.expect("]")?;
                        break;
                    }
                }
                Kind::Items(items, repeat)
            }
            _ if self.take("{") => {
                let mut pairs = vec![];
                while !self.take("}") {
                    let key = self.expr(0)?;
                    self.expect(":")?;
                    pairs.push((key, self.expr(0)?));
                    if !self.take(",") {
                        self.expect("}")?;
                        break;
                    }
                }
                Kind::Map(pairs)
            }
            _ if self.take("match") => self.match_expr()?,
            Tag::Word => {
                let name = self.path()?;
                let types = if self.type_call() {
                    self.type_args()?
                } else {
                    vec![]
                };
                if !types.is_empty() || self.is("(") {
                    self.expect("(")?;
                    Kind::Call(name, types, self.args()?)
                } else {
                    Kind::Var(name)
                }
            }
            _ => return Err(at.error("E015", "expected an expression")),
        };
        Expr::new(at, kind)
    }

    fn path(&mut self) -> Result<Name> {
        let mut first = self.name()?;
        while self.take("::") {
            first.text.push_str("::");
            first.text.push_str(&self.name()?.text);
        }
        Ok(first)
    }
    fn args(&mut self) -> Result<Args> {
        let mut args = Vec::new();
        while !self.take(")") {
            let label = if self.looks_named(":") {
                let name = self.name()?;
                self.bump();
                Some(name)
            } else {
                None
            };
            args.push((label, self.expr(0)?));
            if !self.take(",") {
                self.expect(")")?;
                break;
            }
        }
        Ok(args)
    }
    fn generics(&mut self) -> Result<Vec<Generic>> {
        let mut names = vec![];
        if self.is("<") {
            self.mark(|m| m.angle = true);
            self.bump();
            loop {
                let name = self.name()?;
                let key = self.take(":");
                if key {
                    self.expect("Key")?;
                }
                names.push(Generic { name, key });
                if !self.take(",") {
                    break;
                }
            }
            self.mark(|m| m.angle = true);
            self.expect(">")?;
        }
        Ok(names)
    }
    // Only treat '<' as a call suffix if balanced type arguments precede '('.
    fn type_call(&self) -> bool {
        if !self.is("<") {
            return false;
        }
        let mut depth = 0;
        for (i, t) in self.tokens.iter().enumerate().skip(self.i) {
            if matches!(t.tag, Tag::Word | Tag::Integer) {
                continue;
            }
            if t.tag != Tag::Symbol {
                return false;
            }
            match t.value.as_ref() {
                "<" => depth += 1,
                ">" => {
                    depth -= 1;
                    if depth == 0 {
                        return self.tokens[i + 1].tag == Tag::Symbol
                            && self.tokens[i + 1].value == "(";
                    }
                }
                "," | "[" | "]" | ";" | "::" => {}
                _ => return false,
            }
        }
        false
    }
    fn finish_type(&mut self) -> Result<()> {
        self.mark(|m| m.angle = true);
        if self.is(">=") {
            self.tokens[self.i].value = "=".into();
            self.tokens[self.i].at.column += 1;
            Ok(())
        } else {
            self.expect(">")
        }
    }
    fn type_args(&mut self) -> Result<Vec<Spec>> {
        self.mark(|m| m.angle = true);
        self.expect("<")?;
        let mut types = vec![self.spec()?];
        while self.take(",") {
            types.push(self.spec()?);
        }
        self.finish_type()?;
        Ok(types)
    }
    fn size(&mut self) -> Result<usize> {
        let token = self.bump();
        if token.tag == Tag::Integer {
            if let Ok(n) = token.value.parse::<usize>() {
                if n <= 65536 {
                    return Ok(n);
                }
            }
        }
        Err(token
            .at
            .error("E017", "expected an array length from 0 to 65536"))
    }
    fn spec(&mut self) -> Result<Spec> {
        self.enter()?;
        let at = self.here().at;
        let spec = if self.take("[") {
            let item = self.spec()?;
            let size = if self.take(";") {
                Some(self.size()?)
            } else {
                None
            };
            self.expect("]")?;
            let text = if size.is_some() { "Array" } else { "List" }.into();
            Spec {
                name: Name { at, text },
                args: vec![item],
                size,
            }
        } else {
            let name = self.path()?;
            let mut size = None;
            let args = if name.text == "Array" && self.is("<") {
                self.mark(|m| m.angle = true);
                self.bump();
                let el = self.spec()?;
                self.expect(",")?;
                size = Some(self.size()?);
                self.finish_type()?;
                vec![el]
            } else if self.is("<") {
                self.type_args()?
            } else {
                vec![]
            };
            Spec { name, args, size }
        };
        self.depth -= 1;
        Ok(spec)
    }
    fn match_expr(&mut self) -> Result<Kind> {
        let subject = self.expr(0)?;
        self.mark(|m| m.block = true);
        self.expect("{")?;
        let mut arms = vec![];
        while !self.take("}") {
            self.mark(|m| m.line = true);
            let tag = if self.is("true") || self.is("false") {
                let tok = self.bump();
                Name {
                    at: tok.at,
                    text: tok.value.into_owned(),
                }
            } else {
                self.path()?
            };
            let mut bindings = vec![];
            if self.take("(") {
                while !self.take(")") {
                    bindings.push(self.name()?);
                    if !self.take(",") {
                        self.expect(")")?;
                        break;
                    }
                }
            }
            self.expect("=>")?;
            let block = self.is("{");
            let body = if block {
                ArmBody::Block(self.block()?)
            } else {
                ArmBody::Value(self.expr(0)?)
            };
            arms.push(Arm {
                tag,
                bindings,
                body,
            });
            if !self.take(",") && !block {
                self.expect("}")?;
                break;
            }
        }
        Ok(Kind::Match(Box::new(subject), arms))
    }
}
