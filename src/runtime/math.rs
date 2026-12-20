impl Runtime {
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
