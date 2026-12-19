use crate::{
    ast::*,
    lex::{Tag, Token},
    Result,
};

const RESERVED: &[&str] = &[
    "fn", "uses", "let", "var", "if", "else", "while", "for", "in", "return", "true", "false",
    "struct", "test",
];

pub fn module(tokens: Vec<Token>) -> Result<Module> {
    let mut p = Parser {
        tokens,
        i: 0,
        depth: 0,
    };
    let mut module = Module::default();
    while p.here().tag != Tag::End {
        if p.take("fn") {
            let name = p.name()?;
            p.expect("(")?;
            let params = p.fields(")")?;
            let result = if p.take("->") { Some(p.name()?) } else { None };
            let mut effects = Vec::new();
            if p.take("uses") {
                loop {
                    effects.push(p.name()?);
                    if !p.take(",") {
                        break;
                    }
                }
            }
            let body = p.block()?;
            module.functions.push(Function {
                name,
                params,
                result,
                effects,
                body,
            });
        } else if p.take("struct") {
            let name = p.name()?;
            p.expect("{")?;
            module.records.push((name, p.fields("}")?));
        } else if p.take("test") {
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
                    text: t.value,
                },
                p.block()?,
            ));
        } else {
            return Err(p
                .here()
                .at
                .error("E010", "expected fn, struct or test at module scope"));
        }
    }
    Ok(module)
}

struct Parser {
    tokens: Vec<Token>,
    i: usize,
    depth: usize,
}

impl Parser {
    fn here(&self) -> &Token {
        &self.tokens[self.i]
    }
    fn bump(&mut self) -> Token {
        let t = self.here().clone();
        if t.tag != Tag::End {
            self.i += 1;
        }
        t
    }
    fn is(&self, text: &str) -> bool {
        let t = self.here();
        matches!(t.tag, Tag::Word | Tag::Symbol) && t.value == text
    }
    fn take(&mut self, text: &str) -> bool {
        if !self.is(text) {
            return false;
        }
        self.bump();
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
        if t.tag != Tag::Word || RESERVED.contains(&t.value.as_str()) {
            return Err(t.at.error("E012", "expected an identifier"));
        }
        let t = self.bump();
        Ok(Name {
            at: t.at,
            text: t.value,
        })
    }
    fn fields(&mut self, close: &str) -> Result<Fields> {
        let mut fields = Vec::new();
        while !self.take(close) {
            let name = self.name()?;
            self.expect(":")?;
            fields.push((name, self.name()?));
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
    fn block(&mut self) -> Result<Block> {
        self.enter()?;
        self.expect("{")?;
        let mut stmts = Vec::new();
        while !self.take("}") {
            if self.here().tag == Tag::End {
                return Err(self.here().at.error("E011", "expected '}'"));
            }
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
                Some(self.name()?)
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
            self.expect("..")?;
            Ok(Stmt::For(name, start, self.expr(0)?, self.block()?))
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
        let mut chain = 0;
        while self.here().tag == Tag::Symbol {
            let priority = match self.here().value.as_str() {
                "||" => 1,
                "&&" => 2,
                "==" | "!=" => 3,
                "<" | "<=" | ">" | ">=" => 4,
                "+" | "-" => 5,
                "*" | "/" | "%" => 6,
                "." => 8,
                _ => break,
            };
            if priority < min {
                break;
            }
            chain += 1;
            if chain > 64 {
                return Err(self
                    .here()
                    .at
                    .error("E013", "split this expression into smaller bindings"));
            }
            let op = self.bump();
            let kind = if priority == 8 {
                Kind::Field(Box::new(left), self.name()?)
            } else {
                Kind::Binary(Box::new(left), op.value, Box::new(self.expr(priority + 1)?))
            };
            left = Expr { at: op.at, kind };
        }
        self.depth -= 1;
        Ok(left)
    }
    fn atom(&mut self) -> Result<Expr> {
        let at = self.here().at;
        let kind = match self.here().tag.clone() {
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
            Tag::Text => Kind::Text(self.bump().value),
            _ if self.take("true") => Kind::Bool(true),
            _ if self.take("false") => Kind::Bool(false),
            _ if self.take("(") => {
                let value = self.expr(0)?;
                self.expect(")")?;
                return Ok(value);
            }
            _ if self.is("-") || self.is("!") => {
                let op = self.bump().value;
                if op == "-"
                    && self.here().tag == Tag::Integer
                    && self.here().value == "9223372036854775808"
                {
                    self.bump();
                    Kind::Int(i64::MIN)
                } else {
                    Kind::Unary(op, Box::new(self.expr(7)?))
                }
            }
            Tag::Word => {
                let name = self.name()?;
                if self.take("(") {
                    let mut args = Vec::new();
                    while !self.take(")") {
                        let label = if self.looks_named(":") {
                            let label = self.name()?;
                            self.bump();
                            Some(label)
                        } else {
                            None
                        };
                        args.push((label, self.expr(0)?));
                        if !self.take(",") {
                            self.expect(")")?;
                            break;
                        }
                    }
                    Kind::Call(name, args)
                } else {
                    Kind::Var(name)
                }
            }
            _ => return Err(at.error("E015", "expected an expression")),
        };
        Ok(Expr { at, kind })
    }
}
