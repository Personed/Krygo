// Explicit seeds keep pure calls independent of task scheduling and replay.
// SplitMix64's output mixer is used for repeatable sampling, never for secrets.
fn sample_word(seed: u64) -> u64 {
    let mut n = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
    n = (n ^ (n >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    n = (n ^ (n >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    n ^ (n >> 31)
}

impl Runtime {
    fn random_next(&self, seed: i64) -> i64 {
        sample_word(seed as u64) as i64
    }

    fn random_range(&self, seed: i64, low: i64, high: i64) -> Result<i64, String> {
        if high <= low {
            return Err("expected a nonempty half-open range".into());
        }
        let span = high.wrapping_sub(low) as u64;
        // Discard the short remainder interval of the 64-bit state space.
        let threshold = span.wrapping_neg() % span;
        let mut state = seed as u64;
        loop {
            let n = sample_word(state);
            if n >= threshold {
                return Ok(low.wrapping_add((n % span) as i64));
            }
            state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        }
    }

    fn uuid_from_seed(&self, seed: i64) -> String {
        // UUID version 8, RFC variant. Only 64 bits of input entropy.
        let first = sample_word(seed as u64);
        let last = sample_word(first);
        format!(
            "{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
            first >> 32,
            (first >> 16) & 0xffff,
            first & 0xfff | 0x8000,
            (last >> 48) & 0x3fff | 0x8000,
            last & 0xffff_ffff_ffff
        )
    }

    fn uuid_parse(&self, value: &str) -> Result<String, String> {
        if value.len() == 36
            && value.bytes().enumerate().all(|(i, b)| {
                if matches!(i, 8 | 13 | 18 | 23) {
                    b == b'-'
                } else {
                    b.is_ascii_hexdigit()
                }
            })
        {
            Ok(value.to_ascii_lowercase())
        } else {
            Err("expected an 8-4-4-4-12 hexadecimal UUID".into())
        }
    }
}
