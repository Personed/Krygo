impl Runtime {
    fn csv_parse(&self, data: &str) -> Result<Vec<Vec<String>>, String> {
        if data.len() > MAX_BYTES {
            return Err("CSV exceeds 1 MiB".into());
        }
        let mut rows = Vec::new();
        let mut chars = data.chars().peekable();
        let mut count = 0;
        while chars.peek().is_some() {
            let mut row = Vec::new();
            loop {
                count += 1;
                if count > 65536 {
                    return Err("CSV exceeds 65536 fields".into());
                }
                let mut field = String::new();
                if chars.next_if_eq(&'"').is_some() {
                    loop {
                        match chars.next().ok_or("unterminated CSV quote")? {
                            '"' if chars.next_if_eq(&'"').is_none() => break,
                            c => field.push(c),
                        }
                    }
                } else {
                    while let Some(c) = chars.next_if(|&c| !matches!(c, ',' | '\n' | '\r' | '"')) {
                        field.push(c);
                    }
                }
                row.push(field);
                match chars.next() {
                    Some(',') => continue,
                    Some('\r') if chars.next_if_eq(&'\n').is_some() => break,
                    Some('\n') | None => break,
                    _ => return Err("expected CSV separator or line ending".into()),
                }
            }
            rows.push(row);
        }
        Ok(rows)
    }

    fn csv_stringify(&self, rows: &[Vec<String>]) -> Result<String, String> {
        let mut output = String::new();
        let mut count = 0;
        for row in rows {
            if row.is_empty() {
                return Err("CSV rows require at least one field".into());
            }
            for (i, value) in row.iter().enumerate() {
                count += 1;
                if count > 65536 || value.len() > MAX_BYTES.saturating_sub(output.len()) {
                    return Err("CSV exceeds 1 MiB or 65536 fields".into());
                }
                if i != 0 {
                    output.push(',');
                }
                if value.contains([',', '\r', '\n', '"']) {
                    output.push('"');
                    for c in value.chars() {
                        if c == '"' {
                            output.push(c);
                        }
                        output.push(c);
                    }
                    output.push('"');
                } else {
                    output.push_str(value);
                }
            }
            output.push_str("\r\n");
            if output.len() > MAX_BYTES {
                return Err("CSV exceeds 1 MiB".into());
            }
        }
        Ok(output)
    }
}
