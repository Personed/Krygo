// Standard functions share a calling convention, including pure methods.
const MAX_BYTES: usize = 1_048_576;
fn join_strings(parts: &[&str], sep: &str) -> String {
    parts.join(sep)
}

// Trimming before joining saves a second allocation. A whitespace-only
// edge can expose the separator, so fall back to trimming the full text.
fn trimmed_join(parts: &mut [&str], sep: &str) -> String {
    let last = parts.len() - 1;
    let left = parts[0].trim_start();
    let right = parts[last].trim_end();
    if left.is_empty() || right.is_empty() {
        return parts.join(sep).trim().to_owned();
    }
    parts[0] = left;
    parts[last] = right;
    parts.join(sep)
}

impl Runtime {
    fn text_upper(&self, s: &str) -> String {
        s.to_uppercase()
    }
    fn text_lower(&self, s: &str) -> String {
        s.to_lowercase()
    }
    fn text_starts_with(&self, s: &str, p: &str) -> bool {
        s.starts_with(p)
    }
    fn text_ends_with(&self, s: &str, p: &str) -> bool {
        s.ends_with(p)
    }
    fn text_contains(&self, s: &str, p: &str) -> bool {
        s.contains(p)
    }
    fn text_replace(&self, s: &str, from: &str, to: &str) -> String {
        s.replace(from, to)
    }
    fn text_join(&self, parts: &[String], sep: &str) -> String {
        parts.join(sep)
    }
    fn text_lines(&self, s: &str) -> Vec<String> {
        s.lines().map(str::to_owned).collect()
    }
    fn math_min(&self, a: i64, b: i64) -> i64 {
        a.min(b)
    }
    fn math_max(&self, a: i64, b: i64) -> i64 {
        a.max(b)
    }
    fn math_abs(&self, n: i64) -> Option<i64> {
        n.checked_abs()
    }
    fn math_clamp(&self, n: i64, low: i64, high: i64) -> Option<i64> {
        (low <= high).then(|| n.clamp(low, high))
    }
    fn math_sqrt(&self, n: f64) -> Option<f64> {
        (n >= 0.0 && n.is_finite()).then(|| n.sqrt())
    }
}
