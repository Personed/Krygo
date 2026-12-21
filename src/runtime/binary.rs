impl Runtime {
    fn bytes_read(&self, name: String) -> Result<Vec<i64>, String> {
        let data = if matches!(*self.trace.borrow(), Trace::Live) {
            self.read_file(&name)?
        } else {
            let hex = self.exchange("bytes.read", &[&name], || {
                Ok(hex_encode(&self.read_file(&name)?))
            })?;
            if hex.len() > MAX_BYTES * 2 {
                fail("oversized bytes.read trace result");
            }
            hex_decode(&hex).unwrap_or_else(|| fail("invalid bytes.read trace result"))
        };
        Ok(data.into_iter().map(i64::from).collect())
    }

    fn bytes_write(&self, name: String, data: Vec<i64>) -> Result<i64, String> {
        if data.len() > MAX_BYTES {
            return Err("file exceeds 1 MiB".into());
        }
        let bytes = checked_bytes(&data)?;
        let payload = if matches!(*self.trace.borrow(), Trace::Live) {
            String::new()
        } else {
            hex_encode(&bytes)
        };
        self.store_file("bytes.write", &name, &bytes, &payload)
    }
}
