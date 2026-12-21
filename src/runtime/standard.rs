// Only names validated by --allow-env reach the OS, even on systems
// whose environment lookup is case-insensitive.
impl Runtime {
    fn env_get(&self, name: String) -> Result<String, String> {
        self.exchange("env.get", &[&name], || {
            if !self.env_keys.contains(&name) {
                return Err("Env denied: pass --allow-env KEY".into());
            }
            std::env::var(&name).map_err(|error| match error {
                std::env::VarError::NotPresent => "variable is unset".into(),
                std::env::VarError::NotUnicode(_) => "expected UTF-8 environment value".into(),
            })
        })
    }

    fn time_seconds(&self, n: i64) -> Option<i64> {
        n.checked_mul(1_000).filter(|&ms| ms >= 0)
    }

    fn time_minutes(&self, n: i64) -> Option<i64> {
        n.checked_mul(60_000).filter(|&ms| ms >= 0)
    }

    fn time_sleep_ms(&self, ms: i64) -> Result<i64, String> {
        let delay = u64::try_from(ms).map_err(|_| "negative duration")?;
        let ack = self.exchange("time.sleep", &[&ms.to_string()], || {
            std::thread::sleep(std::time::Duration::from_millis(delay));
            Ok(String::new())
        })?;
        if !ack.is_empty() {
            fail("invalid time.sleep trace result")
        }
        Ok(ms)
    }

    fn time_iso8601(&self, ms: i64) -> Option<String> {
        // Count days from January 1, year 1 in the proleptic Gregorian
        // calendar. Euclidean division also handles pre-epoch timestamps.
        fn start(year: i64) -> i64 {
            let n = year - 1;
            365 * n + n / 4 - n / 100 + n / 400
        }
        let days = start(1970) + ms.div_euclid(86_400_000);
        if !(0..start(10000)).contains(&days) {
            return None;
        }
        let (mut year, mut upper) = (1, 10000);
        while upper - year > 1 {
            let mid = (upper + year) / 2;
            if start(mid) <= days {
                year = mid;
            } else {
                upper = mid;
            }
        }
        let feb = 28 + (start(year + 1) - start(year) - 365);
        let mut day = days - start(year) + 1;
        let mut month = 1;
        for length in [31, feb, 31, 30, 31, 30, 31, 31, 30, 31, 30] {
            if day <= length {
                break;
            }
            day -= length;
            month += 1;
        }
        let time = ms.rem_euclid(86_400_000);
        Some(format!(
            "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z",
            time / 3_600_000,
            time / 60_000 % 60,
            time / 1_000 % 60,
            time % 1_000
        ))
    }
}
