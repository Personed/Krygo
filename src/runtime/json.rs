// JSON is a closed Krygo enum. Reject ambiguous or lossy integers, duplicate
// keys and invalid Unicode instead of silently changing a saved profile.
use Data_Json as JsonValue;
const JSON_DEPTH: usize = 64;
const JSON_SIZE: &str = "JSON exceeds 1 MiB";
struct JsonReader<'a> {
    source: &'a str,
    pos: usize,
}
impl JsonReader<'_> {
    fn error(&self, message: &str) -> String {
        format!("JSON at byte {}: {message}", self.pos)
    }
    fn byte(&self) -> Option<u8> {
        self.source.as_bytes().get(self.pos).copied()
    }
    fn take(&mut self, s: &str) -> bool {
        if self.source[self.pos..].starts_with(s) {
            self.pos += s.len();
            true
        } else {
            false
        }
    }
    fn expect(&mut self, s: &str) -> Result<(), String> {
        if self.take(s) {
            Ok(())
        } else {
            Err(self.error(&format!("expected '{s}'")))
        }
    }
    fn spaces(&mut self) {
        while matches!(self.byte(), Some(b' ' | b'\t' | b'\r' | b'\n')) {
            self.pos += 1
        }
    }
    fn value(&mut self, depth: usize) -> Result<JsonValue, String> {
        use JsonValue::*;
        self.spaces();
        if depth >= JSON_DEPTH && matches!(self.byte(), Some(b'[' | b'{')) {
            return Err(self.error("nesting exceeds 64 levels"));
        }
        if self.take("null") {
            return Ok(Case_Null);
        }
        if self.take("false") {
            return Ok(Case_Bool(false));
        }
        if self.take("true") {
            return Ok(Case_Bool(true));
        }
        if self.byte() == Some(b'"') {
            return Ok(Case_String(self.string()?));
        }
        if self.take("[") {
            let mut values = Vec::new();
            self.spaces();
            if !self.take("]") {
                loop {
                    values.push(self.value(depth + 1)?);
                    self.spaces();
                    if self.take("]") {
                        break;
                    }
                    self.expect(",")?;
                }
            }
            return Ok(Case_Array(values));
        }
        if self.take("{") {
            let mut fields = std::collections::BTreeMap::new();
            self.spaces();
            if !self.take("}") {
                loop {
                    self.spaces();
                    let name = self.string()?;
                    self.spaces();
                    self.expect(":")?;
                    let value = self.value(depth + 1)?;
                    if fields.insert(name, value).is_some() {
                        return Err(self.error("duplicate object key"));
                    }
                    self.spaces();
                    if self.take("}") {
                        break;
                    }
                    self.expect(",")?;
                }
            }
            return Ok(Case_Object(fields));
        }
        self.number()
    }
    fn digits(&mut self) -> Result<(), String> {
        let start = self.pos;
        while matches!(self.byte(), Some(b'0'..=b'9')) {
            self.pos += 1
        }
        if start == self.pos {
            Err(self.error("expected a digit"))
        } else {
            Ok(())
        }
    }
    fn number(&mut self) -> Result<JsonValue, String> {
        let start = self.pos;
        self.take("-");
        if !self.take("0") {
            self.digits()?
        }
        let mut float = false;
        if self.take(".") {
            float = true;
            self.digits()?
        }
        if self.take("e") || self.take("E") {
            float = true;
            if !self.take("-") {
                self.take("+");
            }
            self.digits()?;
        }
        let lexeme = &self.source[start..self.pos];
        if float {
            lexeme
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite())
                .map(JsonValue::Case_Float)
                .ok_or_else(|| self.error("number out of range"))
        } else {
            lexeme
                .parse::<i64>()
                .map(JsonValue::Case_Int)
                .map_err(|_| self.error("integer out of range"))
        }
    }
    fn hex_quad(&mut self) -> Result<u32, String> {
        let mut n = 0;
        for _ in 0..4 {
            let d = self
                .byte()
                .and_then(|b| (b as char).to_digit(16))
                .ok_or_else(|| self.error("invalid Unicode escape"))?;
            self.pos += 1;
            n = n * 16 + d;
        }
        Ok(n)
    }
    fn unicode(&mut self) -> Result<char, String> {
        let hi = self.hex_quad()?;
        let code = if (0xd800..=0xdbff).contains(&hi) {
            self.expect("\\u")?;
            let lo = self.hex_quad()?;
            if !(0xdc00..=0xdfff).contains(&lo) {
                return Err(self.error("expected low surrogate"));
            }
            0x10000 + ((hi - 0xd800) << 10) + (lo - 0xdc00)
        } else {
            hi
        };
        char::from_u32(code).ok_or_else(|| self.error("invalid Unicode scalar"))
    }
    fn next_char(&mut self) -> Result<char, String> {
        let c = self.source[self.pos..]
            .chars()
            .next()
            .ok_or_else(|| self.error("unterminated string"))?;
        self.pos += c.len_utf8();
        Ok(c)
    }
    fn string(&mut self) -> Result<String, String> {
        self.expect("\"")?;
        let mut s = String::new();
        loop {
            // Quotes, escapes and controls are ASCII. Both ends of a plain
            // run are therefore UTF-8 boundaries, even for multibyte text.
            let start = self.pos;
            while matches!(self.byte(), Some(b) if b >= b' ' && b != b'"' && b != b'\\') {
                self.pos += 1;
            }
            s.push_str(&self.source[start..self.pos]);
            match self.next_char()? {
                '"' => return Ok(s),
                '\\' => s.push(match self.next_char()? {
                    c @ ('"' | '\\' | '/') => c,
                    'b' => '\x08',
                    'f' => '\x0c',
                    'n' => '\n',
                    'r' => '\r',
                    't' => '\t',
                    'u' => self.unicode()?,
                    _ => return Err(self.error("invalid escape")),
                }),
                _ => return Err(self.error("unescaped control character")),
            }
        }
    }
}
fn json_quote(out: &mut String, text: &str) -> Result<(), String> {
    // Account for the unescaped string and quotes up front. Extra bytes
    // from escapes also count against the document limit.
    let mut remaining = MAX_BYTES
        .saturating_sub(out.len())
        .checked_sub(text.len() + 2)
        .ok_or(JSON_SIZE)?;
    out.push('"');
    let mut start = 0;
    for (i, byte) in text.bytes().enumerate() {
        // All special bytes are ASCII, so both slice ends are UTF-8 boundaries.
        let escape = match byte {
            b'"' => "\\\"",
            b'\\' => "\\\\",
            b'\n' => "\\n",
            b'\r' => "\\r",
            b'\t' => "\\t",
            0..=31 => "",
            _ => continue,
        };
        let extra = if escape.is_empty() { 5 } else { 1 };
        remaining = remaining.checked_sub(extra).ok_or(JSON_SIZE)?;
        out.push_str(&text[start..i]);
        if escape.is_empty() {
            write!(out, "\\u{byte:04x}").unwrap();
        } else {
            out.push_str(escape);
        }
        start = i + 1;
    }
    out.push_str(&text[start..]);
    out.push('"');
    Ok(())
}
fn json_emit(out: &mut String, value: &JsonValue, depth: usize) -> Result<(), String> {
    use JsonValue::*;
    match value {
        Case_Null => out.push_str("null"),
        Case_Bool(v) => write!(out, "{v}").unwrap(),
        Case_Int(v) => write!(out, "{v}").unwrap(),
        Case_Float(v) if v.is_finite() => write!(out, "{v:?}").unwrap(),
        Case_Float(_) => return Err("non-finite JSON number".into()),
        Case_String(s) => json_quote(out, s)?,
        Case_Array(_) | Case_Object(_) if depth >= JSON_DEPTH => {
            return Err("JSON nesting exceeds 64 levels".into())
        }
        Case_Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i != 0 {
                    out.push(',')
                }
                json_emit(out, item, depth + 1)?;
            }
            out.push(']');
        }
        Case_Object(fields) => {
            out.push('{');
            for (i, (name, item)) in fields.iter().enumerate() {
                if i != 0 {
                    out.push(',')
                }
                json_quote(out, name)?;
                out.push(':');
                json_emit(out, item, depth + 1)?;
            }
            out.push('}');
        }
    }
    if out.len() > MAX_BYTES {
        return Err(JSON_SIZE.into());
    }
    Ok(())
}
impl Runtime {
    fn json_parse(&self, text: &str) -> Result<JsonValue, String> {
        if text.len() > MAX_BYTES {
            return Err(JSON_SIZE.into());
        }
        let mut reader = JsonReader {
            source: text,
            pos: 0,
        };
        let value = reader.value(0)?;
        reader.spaces();
        if reader.pos != text.len() {
            return Err(reader.error("trailing data"));
        }
        Ok(value)
    }
    fn json_stringify(&self, value: &JsonValue) -> Result<String, String> {
        let mut out = String::new();
        json_emit(&mut out, value, 0)?;
        Ok(out)
    }
    fn json_field(&self, value: &JsonValue, name: &str) -> Option<JsonValue> {
        match value {
            JsonValue::Case_Object(fields) => fields.get(name).cloned(),
            _ => None,
        }
    }
    fn json_at(&self, value: &JsonValue, index: i64) -> Option<JsonValue> {
        match value {
            JsonValue::Case_Array(items) => sequence_get(items, index),
            _ => None,
        }
    }
    fn json_int(&self, value: &JsonValue) -> Option<i64> {
        match value {
            JsonValue::Case_Int(v) => Some(*v),
            _ => None,
        }
    }
    fn json_float(&self, value: &JsonValue) -> Option<f64> {
        match value {
            JsonValue::Case_Float(v) => Some(*v),
            _ => None,
        }
    }
    fn json_bool(&self, value: &JsonValue) -> Option<bool> {
        match value {
            JsonValue::Case_Bool(v) => Some(*v),
            _ => None,
        }
    }
    fn json_string(&self, value: &JsonValue) -> Option<String> {
        match value {
            JsonValue::Case_String(v) => Some(v.clone()),
            _ => None,
        }
    }
}
