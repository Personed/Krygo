// Only included in instrumented Rust test executables.
static HITS: std::sync::Mutex<std::collections::BTreeMap<(usize, usize), u64>> =
    std::sync::Mutex::new(std::collections::BTreeMap::new());

fn cov_hit(file: usize, line: usize) {
    let mut counts = HITS.lock().unwrap();
    *counts.entry((file, line)).or_default() += 1;
}

fn cov_finish() {
    let counts = HITS.lock().unwrap();
    let path = std::env::var_os("KRYGO_COVERAGE_PATH").unwrap();
    let mut output = io::BufWriter::new(io_or_fail(File::create_new(path)));
    let mut last = None;
    let mut hits = 0;
    let mut lines = 0;
    let mut total = 0;
    for &(id, line) in COVERAGE_SITES {
        if last != Some(id) {
            if last.is_some() {
                io_or_fail(writeln!(output, "LF:{lines}\nLH:{hits}\nend_of_record"));
            }
            let name = std::env::var(format!("KRYGO_FILE_{id}")).unwrap();
            io_or_fail(writeln!(output, "SF:{}", name.replace(['\n', '\r'], "_")));
            last = Some(id);
            hits = 0;
            lines = 0;
        }
        let count = counts.get(&(id, line)).copied().unwrap_or(0);
        hits += usize::from(count != 0);
        total += usize::from(count != 0);
        lines += 1;
        io_or_fail(writeln!(output, "DA:{line},{count}"));
    }
    if last.is_some() {
        io_or_fail(writeln!(output, "LF:{lines}\nLH:{hits}\nend_of_record"))
    }
    io_or_fail(output.flush());
    eprintln!("coverage {total}/{} executable lines", COVERAGE_SITES.len());
}
