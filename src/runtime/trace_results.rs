// Shared by the offline reader and generated Rust applications. Check the
// selected exchange before allowing a partial replay to stop.
fn trace_bytes(value: &str) -> bool {
    value.len() <= 2 * 1_048_576
        && value.len() % 2 == 0
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn trace_success(kind: &str, value: &str) -> bool {
    match kind {
        "fs.exists" => matches!(value, "true" | "false"),
        "fs.read" => value.len() <= 1_048_576,
        "bytes.read" => trace_bytes(value),
        "fs.write" | "fs.create" | "bytes.write" | "time.sleep" | "server.bind"
        | "server.reply" => value.is_empty(),
        "http.get" | "http.post" => value.rsplit_once('\n').is_some_and(|(body, code)| {
            body.len() <= 1_048_576 && matches!(code.parse::<u16>(), Ok(100..=599))
        }),
        _ => true,
    }
}
