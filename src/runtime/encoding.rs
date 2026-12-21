// Public byte buffers are List<Int>. Reject every out-of-range element
// before exposing bytes to a decoder or touching a file.
fn checked_bytes(values: &[i64]) -> Result<Vec<u8>, String> {
    values
        .iter()
        .map(|&n| u8::try_from(n).map_err(|_| "expected byte values from 0 through 255".into()))
        .collect()
}

impl Runtime {
    fn bytes_length(&self, values: &[i64]) -> Result<i64, String> {
        if !values.iter().all(|n| (0..=255).contains(n)) {
            return Err("expected byte values from 0 through 255".into());
        }
        Ok(values.len() as i64)
    }

    fn encoding_to_utf8(&self, text: &str) -> Vec<i64> {
        text.bytes().map(i64::from).collect()
    }

    fn encoding_from_utf8(&self, values: &[i64]) -> Result<String, String> {
        String::from_utf8(checked_bytes(values)?).map_err(|_| "invalid UTF-8".into())
    }

    fn encoding_to_hex(&self, values: &[i64]) -> Result<String, String> {
        Ok(hex_encode(&checked_bytes(values)?))
    }

    fn encoding_from_hex(&self, text: &str) -> Result<Vec<i64>, String> {
        let bytes = hex_decode(text).ok_or("invalid hexadecimal")?;
        Ok(bytes.into_iter().map(i64::from).collect())
    }

    fn encoding_to_base64(&self, values: &[i64]) -> Result<String, String> {
        const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let bytes = checked_bytes(values)?;
        let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
        for triple in bytes.chunks(3) {
            let a = triple[0];
            let b = triple.get(1).copied().unwrap_or(0);
            let c = triple.get(2).copied().unwrap_or(0);
            let symbol = |index: u8| ALPHABET[index as usize] as char;
            out.push(symbol(a >> 2));
            out.push(symbol((a & 3) << 4 | b >> 4));
            out.push(if triple.len() >= 2 {
                symbol((b & 15) << 2 | c >> 6)
            } else {
                '='
            });
            out.push(if triple.len() == 3 {
                symbol(c & 63)
            } else {
                '='
            });
        }
        Ok(out)
    }

    fn encoding_from_base64(&self, text: &str) -> Result<Vec<i64>, String> {
        fn digit(b: u8) -> Result<u8, String> {
            match b {
                b'A'..=b'Z' => Ok(b - b'A'),
                b'a'..=b'z' => Ok(b - b'a' + 26),
                b'0'..=b'9' => Ok(b - b'0' + 52),
                b'+' => Ok(62),
                b'/' => Ok(63),
                _ => Err("invalid base64 digit".into()),
            }
        }
        if text.len() % 4 != 0 {
            return Err("invalid base64 length".into());
        }
        let mut out = Vec::with_capacity(text.len() / 4 * 3);
        for (index, quad) in text.as_bytes().chunks_exact(4).enumerate() {
            let last = index + 1 == text.len() / 4;
            let a = digit(quad[0])?;
            let b = digit(quad[1])?;
            out.push(i64::from(a << 2 | b >> 4));
            // Padding is legal only in the final group, with all unused
            // low bits zero. Whitespace and URL-safe digits are rejected.
            if last && quad[2..] == *b"==" && b & 15 == 0 {
                break;
            }
            let c = digit(quad[2])?;
            out.push(i64::from(b << 4 | c >> 2));
            if last && quad[3] == b'=' && c & 3 == 0 {
                break;
            }
            out.push(i64::from(c << 6 | digit(quad[3])?));
        }
        Ok(out)
    }
}
