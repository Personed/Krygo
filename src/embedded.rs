//! Expand only the source fragments requested by a backend. All input is
//! produced and checked by build.rs, never supplied by a Krygo program.
pub fn unpack(mut src: &[u8]) -> String {
    let mut bytes = Vec::with_capacity(src.len() * 2);
    while let Some((&token, rest)) = src.split_first() {
        if token < 128 {
            let (literal, tail) = rest.split_at(token as usize + 1);
            bytes.extend_from_slice(literal);
            src = tail;
        } else {
            // 10llllDD DDDDDDDD or 11llllll plus a 16-bit distance.
            let (len, distance) = if token < 192 {
                let distance = u16::from_be_bytes([token & 3, rest[0]]);
                src = &rest[1..];
                (3 + ((token - 128) >> 2) as usize, distance as usize + 1)
            } else {
                src = &rest[2..];
                (
                    4 + (token - 192) as usize,
                    u16::from_le_bytes([rest[0], rest[1]]) as usize,
                )
            };
            let start = bytes.len() - distance;
            bytes.extend_from_within(start..start + len);
        }
    }
    String::from_utf8(bytes).expect("embedded source")
}
