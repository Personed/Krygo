// Metrics are opt-in and only exist for live traffic. Do not retain headers,
// payloads, addresses or per-request identities.
type HttpStats = std::sync::Arc<std::sync::Mutex<ServerMeasurements>>;
struct ServerMeasurements {
    since: Instant,
    durations: VecDeque<u64>,
    requests: u64,
    rejected: u64,
    reused: u64,
    workers_peak: usize,
    queue_peak: usize,
    worker_jobs: u64,
    parallel: u64,
    active: usize,
    active_peak: usize,
}

impl ServerMeasurements {
    fn start() -> HttpStats {
        std::sync::Arc::new(std::sync::Mutex::new(Self {
            since: Instant::now(),
            durations: VecDeque::with_capacity(1024),
            requests: 0,
            rejected: 0,
            reused: 0,
            workers_peak: 0,
            queue_peak: 0,
            worker_jobs: 0,
            parallel: 0,
            active: 0,
            active_peak: 0,
        }))
    }

    fn report(&self, final_report: bool) {
        let mut times: Vec<_> = self.durations.iter().copied().collect();
        let p95 = if times.is_empty() {
            0
        } else {
            let index = (times.len() * 95).div_ceil(100) - 1;
            *times.select_nth_unstable(index).1
        };
        let rate = self.requests as f64 / self.since.elapsed().as_secs_f64().max(0.000001);
        eprintln!(
            concat!(
                "krygo http: {{\"final\":{},\"requests\":{},\"rejected\":{},",
                "\"reused\":{},\"p95_us\":{},\"requests_per_second\":{:.3},",
                "\"worker_jobs\":{},\"workers_peak\":{},\"queue_peak\":{},",
                "\"parallel\":{},\"active_peak\":{}}}"
            ),
            final_report,
            self.requests,
            self.rejected,
            self.reused,
            p95,
            rate,
            self.worker_jobs,
            self.workers_peak,
            self.queue_peak,
            self.parallel,
            self.active_peak
        );
    }
}

struct HttpSample {
    stats: HttpStats,
    start: Instant,
}
impl HttpSample {
    fn begin(stats: &HttpStats, reused: bool, rejected: bool, parallel: bool) -> Self {
        let mut report = stats.lock().unwrap();
        report.active += 1;
        report.active_peak = report.active_peak.max(report.active);
        report.reused += reused as u64;
        report.rejected += rejected as u64;
        report.parallel += parallel as u64;
        Self {
            stats: stats.clone(),
            start: Instant::now(),
        }
    }
}
impl Drop for HttpSample {
    fn drop(&mut self) {
        let micros = self.start.elapsed().as_micros() as u64;
        let mut report = self.stats.lock().unwrap();
        report.active -= 1;
        report.requests += 1;
        if report.durations.len() == 1024 {
            report.durations.pop_front();
        }
        report.durations.push_back(micros);
        if report.requests % 1024 == 0 {
            report.report(false);
        }
    }
}
