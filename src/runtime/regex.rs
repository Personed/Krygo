// A Thompson NFA tracks the earliest start reaching each instruction. There
// is no recursive backtracking over the input, even for nested quantifiers.
enum RxChar {
    Literal(char),
    Range(char, char),
    Digit,
    Word,
    Space,
    Dot,
}
impl RxChar {
    fn accepts(&self, c: char) -> bool {
        match *self {
            Self::Literal(v) => c == v,
            Self::Range(a, b) => (a..=b).contains(&c),
            Self::Digit => c.is_ascii_digit(),
            Self::Word => c.is_ascii_alphanumeric() || c == '_',
            Self::Space => c.is_whitespace(),
            Self::Dot => c != '\n',
        }
    }
}
enum RxNode {
    Accept,
    Fork(usize, usize),
    Anchor(bool, usize),
    Take(Vec<RxChar>, bool, usize),
}
enum RxExpr {
    Sequence(Vec<RxExpr>),
    Choice(Vec<RxExpr>),
    Repeat(Box<RxExpr>, char),
    Anchor(bool),
    Atom(Vec<RxChar>, bool),
}

struct RxParser<'a>(std::iter::Peekable<std::str::Chars<'a>>);
impl RxParser<'_> {
    fn character(&mut self, c: char) -> Result<RxChar, String> {
        if c != '\\' {
            return Ok(RxChar::Literal(c));
        }
        Ok(match self.0.next().ok_or("missing escaped character")? {
            'n' => RxChar::Literal('\n'),
            'r' => RxChar::Literal('\r'),
            't' => RxChar::Literal('\t'),
            'd' => RxChar::Digit,
            'w' => RxChar::Word,
            's' => RxChar::Space,
            c if c.is_ascii_punctuation() => RxChar::Literal(c),
            _ => return Err("unsupported escape".into()),
        })
    }

    fn class(&mut self) -> Result<RxExpr, String> {
        let negated = self.0.next_if_eq(&'^').is_some();
        let mut class = Vec::new();
        loop {
            let c = self.0.next().ok_or("unterminated character class")?;
            if c == ']' {
                if class.is_empty() {
                    return Err("empty character class".into());
                }
                return Ok(RxExpr::Atom(class, negated));
            }
            let first = self.character(c)?;
            if self.0.next_if_eq(&'-').is_some() {
                if self.0.peek() == Some(&']') {
                    class.extend([first, RxChar::Literal('-')]);
                    continue;
                }
                let end = self.0.next().ok_or("missing range end")?;
                match (first, self.character(end)?) {
                    (RxChar::Literal(a), RxChar::Literal(b)) if a <= b => {
                        class.push(RxChar::Range(a, b))
                    }
                    _ => return Err("invalid character range".into()),
                }
            } else {
                class.push(first)
            }
        }
    }

    fn parse(&mut self, depth: usize) -> Result<RxExpr, String> {
        if depth > 64 {
            return Err("regular expression nesting exceeds 64".into());
        }
        let mut alternatives = Vec::new();
        let mut terms = Vec::new();
        loop {
            let c = self.0.next();
            let mut expr = match c {
                None if depth != 0 => return Err("missing ')'".into()),
                Some(')') if depth == 0 => return Err("unexpected ')'".into()),
                None | Some(')') => break,
                Some('|') => {
                    alternatives.push(RxExpr::Sequence(std::mem::take(&mut terms)));
                    continue;
                }
                Some('(') => self.parse(depth + 1)?,
                Some('[') => self.class()?,
                Some('^') => RxExpr::Anchor(true),
                Some('$') => RxExpr::Anchor(false),
                Some('.') => RxExpr::Atom(vec![RxChar::Dot], false),
                Some('?' | '*' | '+') => return Err("unexpected quantifier".into()),
                Some('{' | '}' | ']') => return Err("unsupported regular expression syntax".into()),
                Some(c) => RxExpr::Atom(vec![self.character(c)?], false),
            };
            if let Some(q) = self.0.next_if(|c| matches!(c, '*' | '+' | '?')) {
                if matches!(expr, RxExpr::Anchor(_)) {
                    return Err("unexpected quantifier after anchor".into());
                }
                expr = RxExpr::Repeat(Box::new(expr), q);
            }
            terms.push(expr);
        }
        let seq = RxExpr::Sequence(terms);
        if alternatives.is_empty() {
            Ok(seq)
        } else {
            alternatives.push(seq);
            Ok(RxExpr::Choice(alternatives))
        }
    }
}

impl RxExpr {
    fn compile(self, next: usize, program: &mut Vec<RxNode>) -> usize {
        match self {
            Self::Sequence(terms) => {
                return terms
                    .into_iter()
                    .rev()
                    .fold(next, |tail, term| term.compile(tail, program));
            }
            Self::Choice(branches) => {
                let mut alternatives = branches
                    .into_iter()
                    .map(|e| e.compile(next, program))
                    .collect::<Vec<_>>();
                let mut first = alternatives.pop().unwrap();
                for second in alternatives {
                    program.push(RxNode::Fork(first, second));
                    first = program.len() - 1;
                }
                return first;
            }
            Self::Repeat(value, q) => {
                let split = program.len();
                program.push(RxNode::Accept);
                let body = value.compile(if q == '?' { next } else { split }, program);
                program[split] = RxNode::Fork(body, next);
                return if q == '+' { body } else { split };
            }
            Self::Anchor(start) => program.push(RxNode::Anchor(start, next)),
            Self::Atom(chars, negate) => program.push(RxNode::Take(chars, negate, next)),
        }
        program.len() - 1
    }
}

fn regex_span(pattern: &str, input: &str) -> Result<Option<(usize, usize)>, String> {
    if pattern.len() > 2048
        || input.len() > MAX_BYTES
        || pattern.len().saturating_mul(input.len()) > 32 * MAX_BYTES
    {
        return Err("regular expression work limit exceeded".into());
    }
    let parsed = RxParser(pattern.chars().peekable()).parse(0)?;
    let mut program = vec![RxNode::Accept];
    let entry = parsed.compile(0, &mut program);
    let mut seen = vec![usize::MAX; program.len()];
    let mut current = Vec::new();
    let mut next = Vec::new();
    let mut stack = Vec::new();
    let mut best = None;
    // Use byte positions only at UTF-8 boundaries, including the empty suffix.
    for (pos, c) in input
        .char_indices()
        .chain(std::iter::once((input.len(), '\0')))
    {
        current.push((entry, pos));
        for (pc, start) in current.drain(..) {
            stack.push(pc);
            while let Some(i) = stack.pop() {
                if seen[i] == pos {
                    continue;
                }
                seen[i] = pos;
                match &program[i] {
                    RxNode::Accept => {
                        if best.map_or(true, |(old, _)| start <= old) {
                            best = Some((start, pos));
                        }
                    }
                    RxNode::Fork(a, b) => stack.extend([*a, *b]),
                    RxNode::Anchor(first, jump) => {
                        if pos == if *first { 0 } else { input.len() } {
                            stack.push(*jump);
                        }
                    }
                    RxNode::Take(chars, negate, jump) => {
                        if pos < input.len() && chars.iter().any(|m| m.accepts(c)) != *negate {
                            next.push((*jump, start));
                        }
                    }
                }
            }
        }
        std::mem::swap(&mut current, &mut next);
    }
    Ok(best)
}

impl Runtime {
    fn regex_find(&self, pattern: &str, input: &str) -> Result<Option<String>, String> {
        Ok(regex_span(pattern, input)?.map(|(a, b)| input[a..b].to_owned()))
    }

    fn regex_is_match(&self, pattern: &str, input: &str) -> Result<bool, String> {
        Ok(regex_span(pattern, input)?.is_some())
    }
}
