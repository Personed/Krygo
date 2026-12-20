//! Token-preserving pretty printer. The parser supplies statement boundaries,
//! block roles and the positions where punctuation has a type-level meaning.
use crate::{
    lex::{self, Tag, Token},
    parse::{self, Layout},
    Result,
};

#[derive(Default)]
struct Writer {
    out: String,
    depth: usize,
}
impl Writer {
    fn newline(&mut self) {
        if !self.out.is_empty() && !self.out.ends_with('\n') {
            self.out.push('\n')
        }
    }
    fn blank(&mut self) {
        self.newline();
        if !self.out.is_empty() && !self.out.ends_with("\n\n") {
            self.out.push('\n')
        }
    }
    fn put(&mut self, text: &str, space: bool) {
        if self.out.is_empty() || self.out.ends_with('\n') {
            for _ in 0..self.depth {
                self.out.push_str("    ")
            }
        } else if space {
            self.out.push(' ')
        }
        self.out.push_str(text)
    }
}
fn spelling(t: &Token, m: Layout) -> String {
    if t.tag == Tag::Text {
        let mut out = String::from("\"");
        for c in t.value.chars() {
            match c {
                '\r' => out.push_str("\\r"),
                '\n' => out.push_str("\\n"),
                '\t' => out.push_str("\\t"),
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                _ => out.push(c),
            }
        }
        out.push('"');
        out
    } else if m.angle && t.value == ">=" {
        "> =".into()
    } else {
        t.value.to_string()
    }
}
fn space(prev: &Token, a: Layout, current: &Token, b: Layout) -> bool {
    let left = if prev.tag == Tag::Symbol {
        prev.value.as_ref()
    } else {
        ""
    };
    let right = if current.tag == Tag::Symbol {
        current.value.as_ref()
    } else {
        ""
    };
    if b.angle || b.index || a.unary || left == "<" && a.angle {
        return false;
    }
    if matches!(left, "(" | "[" | "." | "::" | ".." | "{")
        || matches!(
            right,
            ")" | "]" | "}" | "," | ";" | ":" | "." | "::" | ".." | "?"
        )
    {
        return false;
    }
    if right == "("
        && (left == ">" && a.angle
            || prev.tag == Tag::Word
                && !matches!(
                    prev.value.as_ref(),
                    "if" | "while" | "return" | "in" | "match"
                ))
    {
        return false;
    }
    true
}

struct Frame {
    expand: bool,
    split: bool,
}
/// Parse and format one UTF-8 Krygo module without loading its imports.
pub fn format_source(source: &str) -> Result<String> {
    let mut comments = vec![];
    let tokens = lex::scan(source, 0, &mut |at, s| comments.push((at.line, s)))?;
    let marks = parse::layout(&tokens)?;
    let mut comments = comments.into_iter().peekable();
    let mut frames = Vec::<Frame>::new();
    let mut writer = Writer::default();
    let mut last = 0;
    let mut next_line = false;
    for (i, t) in tokens.iter().enumerate() {
        let m = marks[i];
        let symbol = if t.tag == Tag::Symbol {
            t.value.as_ref()
        } else {
            ""
        };
        let mut section = m.section;
        let mut leading = false;
        while comments
            .peek()
            .is_some_and(|(line, _)| *line <= t.at.line && (*line < t.at.line || t.tag == Tag::End))
        {
            let (line, s) = comments.next().unwrap();
            if line != last {
                leading = true;
                if section || line > last + 1 {
                    writer.blank()
                } else {
                    writer.newline()
                }
                section = false;
            }
            writer.put(s.trim_end(), line == last);
            writer.newline();
            last = line;
        }
        if t.tag == Tag::End {
            break;
        }
        let closing = matches!(symbol, ")" | "]" | "}") || m.angle && matches!(symbol, ">" | ">=");
        if closing {
            let frame = frames.pop().expect("balanced by parser");
            if frame.expand {
                writer.depth -= 1;
                writer.newline()
            }
        }
        if section || (m.line || leading) && t.at.line > last + 1 {
            writer.blank();
        } else if m.line || next_line {
            writer.newline()
        }
        next_line = false;
        let spaced = i > 0 && space(&tokens[i - 1], marks[i - 1], t, m);
        writer.put(&spelling(t, m), spaced);
        if matches!(symbol, "(" | "[" | "{") || m.angle && symbol == "<" {
            let next = &tokens[i + 1];
            let empty = next.tag == Tag::Symbol && matches!(next.value.as_ref(), ")" | "]" | "}");
            let expand = (m.block || m.record) && !empty
                || next.at.line > t.at.line
                    && (!empty || comments.peek().is_some_and(|(n, _)| *n < next.at.line));
            frames.push(Frame {
                expand,
                split: expand && !m.block,
            });
            if expand {
                writer.depth += 1;
                next_line = true
            }
        } else if symbol == "," && frames.last().is_some_and(|f| f.split) {
            next_line = true
        }
        last = t.at.line;
    }
    writer.newline();
    Ok(writer.out)
}
