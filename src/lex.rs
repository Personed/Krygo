use crate::{Pos, Result};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tag {
    Word,
    Integer,
    Decimal,
    Text,
    Symbol,
    End,
}
#[derive(Clone, Debug)]
pub struct Token {
    pub tag: Tag,
    pub at: Pos,
    pub value: String,
}

pub fn tokens(source: &str, file: usize) -> Result<Vec<Token>> {
    scan(source, file, |_, _| {})
}

pub(crate) fn scan(
    source: &str,
    file: usize,
    mut comment: impl FnMut(Pos, String),
) -> Result<Vec<Token>> {
    let mut stream = source.chars().peekable();
    let mut tokens = Vec::new();
    let mut pos = Pos {
        file,
        line: 1,
        column: 1,
    };
    while let Some(c) = stream.next() {
        let at = pos;
        pos.column += 1;
        let mut value = String::from(c);
        let tag = match c {
            '\n' => {
                pos.line += 1;
                pos.column = 1;
                continue;
            }
            c if c.is_whitespace() => continue,
            '/' if stream.peek() == Some(&'/') => {
                while let Some(c) = stream.next_if(|c| *c != '\n') {
                    value.push(c);
                    pos.column += 1;
                }
                comment(at, value);
                continue;
            }
            'a'..='z' | 'A'..='Z' | '_' => {
                while let Some(c) = stream.next_if(|c| c.is_ascii_alphanumeric() || *c == '_') {
                    value.push(c);
                    pos.column += 1;
                }
                Tag::Word
            }
            '0'..='9' => {
                while let Some(c) = stream.next_if(char::is_ascii_digit) {
                    value.push(c);
                    pos.column += 1;
                }
                if stream.peek() == Some(&'.')
                    && stream.clone().nth(1).is_some_and(|n| n.is_ascii_digit())
                {
                    stream.next();
                    value.push('.');
                    pos.column += 1;
                    while let Some(c) = stream.next_if(char::is_ascii_digit) {
                        value.push(c);
                        pos.column += 1;
                    }
                    Tag::Decimal
                } else {
                    Tag::Integer
                }
            }
            '"' => {
                value.clear();
                loop {
                    let ch = stream
                        .next()
                        .ok_or_else(|| at.error("E001", "unterminated string"))?;
                    pos.column += 1;
                    match ch {
                        '"' => break,
                        '\r' | '\n' => return Err(at.error("E001", "use \\n inside strings")),
                        '\\' => {
                            let escape = Pos {
                                file,
                                line: pos.line,
                                column: pos.column - 1,
                            };
                            pos.column += 1;
                            value.push(match stream.next() {
                                Some('n') => '\n',
                                Some('r') => '\r',
                                Some('t') => '\t',
                                Some('"') => '"',
                                Some('\\') => '\\',
                                _ => return Err(escape.error("E002", "unknown string escape")),
                            });
                        }
                        _ => value.push(ch),
                    }
                }
                Tag::Text
            }
            _ => {
                if matches!(
                    (c, stream.peek()),
                    ('-' | '=', Some('>'))
                        | (':', Some(':'))
                        | ('=' | '!' | '<' | '>', Some('='))
                        | ('&', Some('&'))
                        | ('|', Some('|'))
                        | ('.', Some('.'))
                ) {
                    value.push(stream.next().unwrap());
                    pos.column += 1;
                } else if !"(){}[]:,.=+-*/%!<>;?".contains(c) {
                    return Err(at.error("E003", format!("unexpected character {c:?}")));
                }
                Tag::Symbol
            }
        };
        tokens.push(Token { at, tag, value });
    }
    tokens.push(Token {
        at: pos,
        tag: Tag::End,
        value: String::new(),
    });
    Ok(tokens)
}
