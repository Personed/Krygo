use crate::{Pos, Result};
use std::borrow::Cow;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tag {
    Word,
    Integer,
    Decimal,
    Text,
    Symbol,
    End,
}
#[derive(Clone, Debug)]
pub struct Token<'a> {
    pub tag: Tag,
    pub at: Pos,
    pub offset: usize,
    pub value: Cow<'a, str>,
}

pub fn tokens(source: &str, file: usize) -> Result<Vec<Token<'_>>> {
    scan(source, file, |_, _| {})
}

pub(crate) fn scan(
    source: &str,
    file: usize,
    mut comment: impl FnMut(Pos, String),
) -> Result<Vec<Token<'_>>> {
    let mut stream = source.char_indices().peekable();
    let mut tokens = Vec::new();
    let mut pos = Pos {
        file,
        line: 1,
        column: 1,
    };
    while let Some((offset, c)) = stream.next() {
        let at = pos;
        pos.column += 1;
        if c.is_whitespace() {
            if c == '\n' {
                pos.line += 1;
                pos.column = 1;
            }
            continue;
        }
        // Most tokens are literal slices. Allocate only for decoded strings
        // and names that survive into the syntax tree.
        let mut decoded = None;
        let tag = match c {
            '/' if matches!(stream.peek(), Some((_, '/'))) => {
                while stream.next_if(|(_, c)| *c != '\n').is_some() {
                    pos.column += 1;
                }
                let end = stream.peek().map_or(source.len(), |&(i, _)| i);
                comment(at, source[offset..end].to_owned());
                continue;
            }
            'a'..='z' | 'A'..='Z' | '_' => {
                while stream
                    .next_if(|(_, c)| c.is_ascii_alphanumeric() || *c == '_')
                    .is_some()
                {
                    pos.column += 1;
                }
                Tag::Word
            }
            '0'..='9' => {
                while stream.next_if(|(_, c)| c.is_ascii_digit()).is_some() {
                    pos.column += 1;
                }
                if matches!(stream.peek(), Some((_, '.')))
                    && stream
                        .clone()
                        .nth(1)
                        .is_some_and(|(_, n)| n.is_ascii_digit())
                {
                    stream.next();
                    pos.column += 1;
                    while stream.next_if(|(_, c)| c.is_ascii_digit()).is_some() {
                        pos.column += 1;
                    }
                    Tag::Decimal
                } else {
                    Tag::Integer
                }
            }
            '"' => {
                let mut value = String::new();
                loop {
                    let (_, ch) = stream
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
                            value.push(match stream.next().map(|(_, ch)| ch) {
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
                decoded = Some(value);
                Tag::Text
            }
            _ => {
                if matches!(
                    (c, stream.peek().map(|(_, ch)| ch)),
                    ('-' | '=', Some('>'))
                        | (':', Some(':'))
                        | ('=' | '!' | '<' | '>', Some('='))
                        | ('&', Some('&'))
                        | ('|', Some('|'))
                        | ('.', Some('.'))
                ) {
                    stream.next();
                    pos.column += 1;
                } else if !"(){}[]:,.=+-*/%!<>;?".contains(c) {
                    return Err(at.error("E003", format!("unexpected character {c:?}")));
                }
                Tag::Symbol
            }
        };
        let value = if let Some(text) = decoded {
            Cow::Owned(text)
        } else {
            let end = stream.peek().map_or(source.len(), |&(i, _)| i);
            Cow::Borrowed(&source[offset..end])
        };
        tokens.push(Token {
            at,
            tag,
            value,
            offset,
        });
    }
    tokens.push(Token {
        at: pos,
        offset: source.len(),
        tag: Tag::End,
        value: Cow::Borrowed(""),
    });
    Ok(tokens)
}
