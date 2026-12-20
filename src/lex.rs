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
    scan(source, file, &mut |_, _| {})
}

pub(crate) fn scan<'a>(
    source: &'a str,
    file: usize,
    comment: &mut dyn FnMut(Pos, &'a str),
) -> Result<Vec<Token<'a>>> {
    let bytes = source.as_bytes();
    let mut tokens = Vec::with_capacity((source.len() / 2).min(32768));
    let mut pos = Pos {
        file,
        line: 1,
        column: 1,
    };
    let mut i = 0;
    // Identifiers, digits and punctuation are ASCII. Keep byte offsets
    // separate from the Unicode scalar columns reported in diagnostics.
    while let Some(&byte) = bytes.get(i) {
        let offset = i;
        let at = pos;
        i += 1;
        let tag = match byte {
            b'\n' => {
                pos.line += 1;
                pos.column = 1;
                continue;
            }
            b' ' | b'\r' | b'\t' | 11 | 12 => {
                pos.column += 1;
                continue;
            }
            128.. => {
                let c = source[offset..].chars().next().unwrap();
                if !c.is_whitespace() {
                    return Err(at.error("E003", format!("unexpected character {c:?}")));
                }
                i = offset + c.len_utf8();
                pos.column += 1;
                continue;
            }
            b'/' if bytes.get(i) == Some(&b'/') => {
                let rest = &source[offset..];
                let line = rest.split_once('\n').map_or(rest, |(s, _)| s);
                i = offset + line.len();
                pos.column += line.chars().count();
                comment(at, line);
                continue;
            }
            b'a'..=b'z' | b'A'..=b'Z' | b'_' => {
                while matches!(
                    bytes.get(i),
                    Some(b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'_')
                ) {
                    i += 1;
                }
                Tag::Word
            }
            b'0'..=b'9' => {
                while matches!(bytes.get(i), Some(b'0'..=b'9')) {
                    i += 1;
                }
                if bytes.get(i) == Some(&b'.') && matches!(bytes.get(i + 1), Some(b'0'..=b'9')) {
                    i += 2;
                    while matches!(bytes.get(i), Some(b'0'..=b'9')) {
                        i += 1;
                    }
                    Tag::Decimal
                } else {
                    Tag::Integer
                }
            }
            b'"' => {
                let (value, end) = string(source, i, at, &mut pos)?;
                tokens.push(Token {
                    at,
                    offset,
                    tag: Tag::Text,
                    value,
                });
                i = end;
                continue;
            }
            c => {
                if matches!(
                    (c, bytes.get(i)),
                    (b'-' | b'=', Some(b'>'))
                        | (b':', Some(b':'))
                        | (b'=' | b'!' | b'<' | b'>', Some(b'='))
                        | (b'&', Some(b'&'))
                        | (b'|', Some(b'|'))
                        | (b'.', Some(b'.'))
                ) {
                    i += 1;
                } else if !b"(){}[]:,.=+-*/%!<>;?".contains(&c) {
                    return Err(at.error("E003", format!("unexpected character {:?}", c as char)));
                }
                Tag::Symbol
            }
        };
        pos.column += i - offset;
        tokens.push(Token {
            at,
            tag,
            offset,
            value: Cow::Borrowed(&source[offset..i]),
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

fn string<'a>(
    source: &'a str,
    start: usize,
    at: Pos,
    pos: &mut Pos,
) -> Result<(Cow<'a, str>, usize)> {
    let mut chars = source[start..].char_indices();
    let mut decoded = None;
    pos.column += 1; // opening quote
    while let Some((offset, c)) = chars.next() {
        let column = pos.column;
        pos.column += 1;
        match c {
            '"' => {
                let end = start + offset;
                let text = decoded.map_or_else(|| Cow::Borrowed(&source[start..end]), Cow::Owned);
                return Ok((text, end + 1));
            }
            '\r' | '\n' => return Err(at.error("E001", "use \\n inside strings")),
            '\\' => {
                let buf = decoded.get_or_insert_with(|| source[start..start + offset].to_owned());
                pos.column += 1;
                buf.push(match chars.next().map(|(_, ch)| ch) {
                    Some('n') => '\n',
                    Some('r') => '\r',
                    Some('t') => '\t',
                    Some('"') => '"',
                    Some('\\') => '\\',
                    _ => return Err(Pos { column, ..at }.error("E002", "unknown string escape")),
                });
            }
            _ => {
                if let Some(buf) = &mut decoded {
                    buf.push(c)
                }
            }
        }
    }
    Err(at.error("E001", "unterminated string"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unicode_columns_and_byte_offsets_survive_borrowing_and_escapes() {
        let mut comments = vec![];
        let source = "\"é🚗\"\u{a0}name //ação\r\n\u{2003}\"à\\t🚗\"";
        let t = scan(source, 3, &mut |p, s| comments.push((p.line, p.column, s))).unwrap();
        assert!(matches!(t[0].value, Cow::Borrowed("é🚗")));
        assert_eq!((t[1].at.column, t[1].offset), (6, 10));
        assert_eq!(comments, [(1, 11, "//ação\r")]);
        assert_eq!((t[2].at.line, t[2].at.column), (2, 2));
        assert_eq!(t[2].value, "à\t🚗");
        assert_eq!((t[3].offset, t[3].at.column), (source.len(), 8));
        let err = tokens("\"é🚗\\q\"", 3).unwrap_err();
        assert_eq!((err.code, err.at.file, err.at.column), ("E002", 3, 4));
    }
}
