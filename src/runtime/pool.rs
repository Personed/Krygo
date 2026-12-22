// Keep effects, authority and replay on the caller thread. Each socket has
// one owner and each worker can publish at most one unconsumed result.
use std::collections::VecDeque;
use std::sync::mpsc::{self, Receiver, SyncSender};

fn http_setting(name: &str, max: usize) -> Result<Option<usize>, String> {
    let Some(value) = std::env::var_os(name) else {
        return Ok(None);
    };
    value
        .to_str()
        .and_then(|s| s.parse::<usize>().ok())
        .filter(|v| (1..=max).contains(v))
        .map(Some)
        .ok_or_else(|| format!("{name} must be 1..{max}"))
}

struct HttpSession {
    stream: Connection,
    carry: Vec<u8>,
    reused: bool,
}
impl HttpSession {
    fn recycle(&mut self, wire: &mut String) {
        // Preserve all pipelined bytes. On an empty connection reuse the
        // more generous small buffer for the next nonblocking read.
        if self.carry.is_empty()
            && wire.capacity() <= HEADER_LIMIT
            && self.carry.capacity() < wire.capacity()
        {
            wire.clear();
            self.carry = std::mem::take(wire).into_bytes();
        }
    }

    fn expired(&self, queue_time: Option<Duration>) -> bool {
        queue_time.is_some_and(|budget| {
            let start = match &self.stream {
                Connection::Plain(io) => io.start,
                #[cfg(feature = "krygo_tls")]
                Connection::Secure(io) => io.sock.start,
            };
            start.elapsed() >= budget
        })
    }
}
type HttpFrame = Result<(String, Data_HttpRequest), u16>;
enum HttpJob {
    Read(HttpSession, bool),
    Route(
        HttpSession,
        Route,
        Data_HttpRequest,
        bool,
        Option<HttpSample>,
    ),
    Finish(HttpSession, Vec<u8>, bool, bool),
}
enum HttpEvent {
    Frame(HttpSession, HttpFrame),
    Finished(Option<HttpSession>),
}

struct HttpWorker {
    jobs: Option<SyncSender<HttpJob>>,
    thread: std::thread::JoinHandle<()>,
    // Interrupt incomplete requests without truncating final writes.
    #[cfg(not(windows))]
    reader: Option<TcpStream>,
}
impl HttpWorker {
    fn start(
        id: usize,
        events: SyncSender<(usize, HttpEvent)>,
        extended: bool,
        live: bool,
    ) -> io::Result<Self> {
        let (jobs, input) = mpsc::sync_channel(1);
        let thread = std::thread::Builder::new()
            .name(format!("krygo-http-{id}"))
            .spawn(move || {
                let receive = if extended {
                    receive_frame::<true, false>
                } else {
                    receive_frame::<false, false>
                };
                let mut bytes = [0; 4096];
                let mut buffers = RequestBuffers::default();
                // A route only needs scratch buffers. Never send a runtime
                // with ambient grants or an open trace to another thread.
                let mut local = None;
                let mut wire = String::new();
                while let Ok(job) = input.recv() {
                    let event = match job {
                        HttpJob::Read(session, true) => HttpEvent::Frame(session, Err(503)),
                        HttpJob::Read(mut session, false) => {
                            match receive(
                                &mut session.stream,
                                String::new(),
                                &mut session.carry,
                                &mut buffers,
                                &mut bytes,
                                session.reused,
                                live,
                            ) {
                                Ok(None) => HttpEvent::Finished(None),
                                Ok(Some(frame)) => HttpEvent::Frame(session, Ok(frame)),
                                Err(code) => HttpEvent::Frame(session, Err(code)),
                            }
                        }
                        HttpJob::Route(mut session, route, request, mut keep, _sample) => {
                            let rt = local.get_or_insert_with(Runtime::live);
                            let head = request.field_method == "HEAD";
                            let reply = route(rt, &request);
                            if wire_reply(&mut wire, &reply, head, keep).is_none() {
                                keep = false;
                                wire_reply(
                                    &mut wire,
                                    &rt.http_text(500, reason(500).into()),
                                    head,
                                    false,
                                )
                                .unwrap();
                            }
                            rt.reply_buffers.recycle(reply);
                            buffers.recycle(request);
                            session.stream.restart();
                            let next = if keep {
                                session
                                    .stream
                                    .part(wire.as_bytes())
                                    .is_ok()
                                    .then_some(session)
                            } else {
                                let _ = session.stream.send(wire.as_bytes(), false);
                                None
                            };
                            if wire.capacity() > HEADER_LIMIT {
                                wire = String::new();
                            }
                            HttpEvent::Finished(next)
                        }
                        HttpJob::Finish(mut session, wire, keep, rejected) => {
                            if keep {
                                let written = session.stream.part(&wire).is_ok();
                                HttpEvent::Finished(written.then_some(session))
                            } else {
                                let _ = session.stream.send(&wire, rejected);
                                HttpEvent::Finished(None)
                            }
                        }
                    };
                    if events.send((id, event)).is_err() {
                        break;
                    }
                }
            })?;
        Ok(Self {
            jobs: Some(jobs),
            thread,
            #[cfg(not(windows))]
            reader: None,
        })
    }
}

struct HttpPool {
    listener: RequestListener,
    workers: Vec<HttpWorker>,
    worker_limit: usize,
    free: Vec<usize>,
    starter: Option<SyncSender<(usize, HttpEvent)>>,
    events: Receiver<(usize, HttpEvent)>,
    waiting: VecDeque<HttpSession>,
    idle: VecDeque<(Instant, HttpSession)>,
    capacity: usize,
    idle_time: Duration,
    queue_time: Option<Duration>,
    stats: Option<HttpStats>,
    extended: bool,
    live: bool,
    streaming: bool,
    last_accept: Instant,
    #[cfg(windows)]
    stop_reading: std::sync::Arc<std::sync::atomic::AtomicBool>,
}
impl Drop for HttpPool {
    fn drop(&mut self) {
        #[cfg(windows)]
        self.stop_reading
            .store(true, std::sync::atomic::Ordering::Release);
        for worker in &mut self.workers {
            worker.jobs.take();
            #[cfg(windows)]
            worker.thread.thread().unpark();
            #[cfg(not(windows))]
            if let Some(socket) = worker.reader.take() {
                let _ = socket.shutdown(std::net::Shutdown::Both);
            }
        }
        // The result channel has a slot per worker, including on early exit.
        for worker in self.workers.drain(..) {
            if worker.thread.join().is_err() {
                fail("HTTP worker failed");
            }
        }
    }
}

impl HttpPool {
    fn new(
        socket: TcpListener,
        workers: usize,
        capacity: usize,
        idle_time: Duration,
        handler: &Handler,
        live: bool,
    ) -> io::Result<Self> {
        socket.set_nonblocking(true)?;
        let extended = !matches!(handler, Handler::Once(_));
        let (tx, events) = mpsc::sync_channel(workers);
        let mut pool = Self {
            listener: RequestListener::new(socket, false),
            workers: Vec::with_capacity(workers),
            worker_limit: workers,
            // Pop unused slots in order. A returning worker always goes
            // on top, so we reuse it before starting another thread.
            free: (0..workers).rev().collect(),
            starter: Some(tx),
            events,
            waiting: VecDeque::new(),
            idle: VecDeque::new(),
            capacity,
            idle_time,
            queue_time: None,
            stats: None,
            last_accept: Instant::now(),
            streaming: matches!(handler, Handler::Stream(_)),
            #[cfg(windows)]
            stop_reading: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            extended,
            live,
        };
        // On Windows, creating threads during the first burst delays
        // connections already waiting for a worker. Provision them before
        // announcing readiness, as in the original pool.
        if cfg!(windows) {
            for _ in 0..workers {
                pool.start_worker()?;
            }
        }
        Ok(pool)
    }

    fn start_worker(&mut self) -> io::Result<()> {
        let tx = self.starter.as_ref().unwrap().clone();
        let worker = HttpWorker::start(self.workers.len(), tx, self.extended, self.live)?;
        self.workers.push(worker);
        if self.workers.len() == self.worker_limit {
            // Let the receiver observe disconnection if all workers exit.
            self.starter = None;
        }
        Ok(())
    }

    fn submit(&mut self, job: HttpJob) -> Result<(), String> {
        let id = self.free.pop().unwrap();
        if id == self.workers.len() {
            // Complete plaintext frames can stay on the dispatcher for
            // the entire connection. Start a worker only for pending I/O.
            self.start_worker()
                .map_err(|e| format!("HTTP worker: {e}"))?;
        }
        if let Some(stats) = &self.stats {
            let mut report = stats.lock().unwrap();
            report.worker_jobs += 1;
            report.workers_peak = report.workers_peak.max(self.worker_limit - self.free.len());
        }
        let worker = &mut self.workers[id];
        #[cfg(not(windows))]
        if let HttpJob::Read(session, false) = &job {
            worker.reader = Some(
                session
                    .stream
                    .socket()
                    .try_clone()
                    .map_err(|e| e.to_string())?,
            );
        }
        worker
            .jobs
            .as_ref()
            .unwrap()
            .send(job)
            .map_err(|_| "HTTP worker stopped".to_owned())
    }

    // Complete, immediately available frames need no channel round trip.
    // Only a nonblocking read is allowed here. The same framing rules apply
    // on dedicated readers for partial requests, TLS and one-shot serving.
    fn dispatch(
        &mut self,
        mut session: HttpSession,
        buffers: &mut RequestBuffers,
        bytes: &mut [u8; 4096],
    ) -> Result<Option<(HttpSession, HttpFrame)>, String> {
        if self.extended {
            if session.carry.is_empty() {
                if let Some(io) = session.stream.immediate_plain() {
                    // A new client often sends its first bytes just after
                    // accept. Only retry inline if no other peer needs us.
                    let alone = !self.streaming
                        && self.free.len() == self.worker_limit
                        && self.waiting.is_empty()
                        && self.idle.is_empty();
                    while io.remaining().is_ok() {
                        match io.socket.read(bytes) {
                            Ok(size) => {
                                session.carry.extend_from_slice(&bytes[..size]);
                                break;
                            }
                            Err(e)
                                if e.kind() == io::ErrorKind::WouldBlock
                                    && alone
                                    && io.start.elapsed() < Duration::from_micros(100) =>
                            {
                                std::thread::yield_now();
                            }
                            // Winsock can accept a whole burst before its first
                            // payload arrives. Give these sockets another turn
                            // in the bounded FIFO before tying up a reader.
                            #[cfg(windows)]
                            Err(e)
                                if e.kind() == io::ErrorKind::WouldBlock
                                    && !session.reused
                                    && !self.streaming
                                    && self.waiting.len() + self.idle.len() < self.capacity
                                    && io.start.elapsed() < Duration::from_millis(2) =>
                            {
                                self.waiting.push_back(session);
                                self.track_queue();
                                return Ok(None);
                            }
                            Err(_) => break,
                        }
                    }
                }
            }
            if !session.carry.is_empty() {
                match receive_frame::<true, true>(
                    &mut session.stream,
                    String::new(),
                    &mut session.carry,
                    buffers,
                    bytes,
                    session.reused,
                    false,
                ) {
                    Ok(Some(frame)) => return Ok(Some((session, Ok(frame)))),
                    Err(code) => return Ok(Some((session, Err(code)))),
                    Ok(None) => {}
                }
            }
        }
        self.submit(HttpJob::Read(session, false))?;
        Ok(None)
    }

    fn finish(
        &mut self,
        mut session: HttpSession,
        wire: &mut String,
        keep: bool,
        rejected: bool,
    ) -> Result<(), String> {
        // A slow reader must not hold up other connections. Transfer the
        // unsent suffix, even when a write split a UTF-8 scalar.
        let mut sent = 0;
        if !rejected {
            if let Some(io) = session.stream.immediate_plain() {
                sent = match io.socket.write(wire.as_bytes()) {
                    Ok(n) => n,
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => 0,
                    Err(_) => return Ok(()),
                };
                if sent == wire.len() {
                    if keep {
                        session.recycle(wire);
                        return self.park(session);
                    }
                    #[cfg(windows)]
                    let _ = io.socket.shutdown(std::net::Shutdown::Write);
                    return Ok(());
                }
            }
        }
        let mut pending = std::mem::take(wire).into_bytes();
        pending.drain(..sent);
        self.submit(HttpJob::Finish(session, pending, keep, rejected))
    }

    // Only observe arrivals. Polling and moving an idle peer into the
    // ready queue leave the total unchanged and should never take a lock.
    fn track_queue(&self) {
        if let Some(stats) = &self.stats {
            let mut report = stats.lock().unwrap();
            report.queue_peak = report.queue_peak.max(self.waiting.len() + self.idle.len());
        }
    }

    fn park(&mut self, mut session: HttpSession) -> Result<(), String> {
        // A returning worker is free. If the FIFO is full dispatch the
        // oldest request before parking this peer. Only idle peers can
        // be evicted, never a request buffered in the pipeline.
        if self.waiting.len() == self.capacity {
            let oldest = self.waiting.pop_front().unwrap();
            let expired = oldest.expired(self.queue_time);
            self.submit(HttpJob::Read(oldest, expired))?;
        } else if self.waiting.len() + self.idle.len() == self.capacity {
            self.idle.pop_front();
        }
        if !session.carry.is_empty() || session.stream.buffered(&mut session.carry) {
            session.stream.restart();
            self.waiting.push_back(session);
        } else if session.stream.immediate_plain().is_some()
            || session.stream.socket().set_nonblocking(true).is_ok()
        {
            self.idle.push_back((Instant::now(), session));
        }
        self.track_queue();
        Ok(())
    }

    fn wake_idle(&mut self, bytes: &mut [u8; 4096]) {
        // Rotate a bounded batch so a burst of N peers does not require
        // N socket probes for every dispatched response.
        // On Winsock avoid peeking at every peer again while ready
        // frames are queued. Still rotate one for pipeline fairness.
        let budget = if cfg!(windows) && !self.waiting.is_empty() {
            1
        } else {
            8
        };
        for _ in 0..self.idle.len().min(budget) {
            let (since, mut session) = self.idle.pop_front().unwrap();
            if since.elapsed() >= self.idle_time {
                continue;
            }
            // Read once if a plain socket can dispatch immediately. Leave
            // queued bytes in the kernel until a worker is free, and let
            // rustls consume encrypted records itself.
            let ready = match &mut session.stream {
                Connection::Plain(io) if self.waiting.is_empty() && !self.free.is_empty() => {
                    io.socket.read(bytes).map(|n| {
                        session.carry.extend_from_slice(&bytes[..n]);
                        n
                    })
                }
                _ => session.stream.socket().peek(&mut [0]),
            };
            match ready {
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    self.idle.push_back((since, session))
                }
                Ok(n) if n > 0 => {
                    if session.stream.immediate_plain().is_some()
                        || session.stream.socket().set_nonblocking(false).is_ok()
                    {
                        session.stream.restart();
                        self.waiting.push_back(session);
                        if cfg!(windows) && !self.free.is_empty() {
                            break;
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn accept(
        &mut self,
        transport: &Transport,
        block: bool,
    ) -> Result<Option<HttpSession>, String> {
        // With no peers there is nothing to poll. Accept the first
        // connection in blocking mode, then admit a bounded burst.
        if block {
            self.listener
                .socket
                .set_nonblocking(false)
                .map_err(|e| e.to_string())?;
        }
        let stream = loop {
            match self.listener.accept(matches!(transport, Transport::Off)) {
                Ok(stream) => break stream,
                Err(e) if !block && e.kind() == io::ErrorKind::WouldBlock => return Ok(None),
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(format!("accept: {e}")),
            }
        };
        if block {
            self.listener
                .socket
                .set_nonblocking(true)
                .map_err(|e| e.to_string())?;
        } else if !stream.immediate {
            // Some socket providers inherit nonblocking mode.
            stream
                .socket
                .set_nonblocking(false)
                .map_err(|e| e.to_string())?;
        }
        #[cfg(windows)]
        let stream = Deadline {
            stop_reading: Some(self.stop_reading.clone()),
            ..stream
        };
        self.last_accept = stream.start;
        // Let TCP coalesce consecutive plaintext chunks as in the serial
        // server. TLS still needs prompt delivery of handshake records.
        if !self.streaming || !matches!(transport, Transport::Off) {
            let _ = stream.socket.set_nodelay(true);
        }
        Ok(Some(HttpSession {
            stream: transport.wrap(stream)?,
            carry: Vec::new(),
            reused: false,
        }))
    }

    fn next(
        &mut self,
        transport: &Transport,
        buffers: &mut RequestBuffers,
        bytes: &mut [u8; 4096],
    ) -> Result<(HttpSession, HttpFrame), String> {
        // A local client often issues another request just after reading
        // its response. Give it a short turn before the first timed wait.
        let active_wait = Duration::from_micros(250);
        let mut fast_until = Instant::now() + active_wait;
        let mut completed = self.events.try_recv().ok();
        // Winsock can complete a burst of connections before any client
        // starts sending. Keep only one wave of speculative work for
        // plaintext keep-alive, so early sessions can make progress.
        let fair_accept = cfg!(windows)
            && self.extended
            && !self.streaming
            && matches!(transport, Transport::Off);
        let waves = if fair_accept { 1 } else { 4 };
        let burst = self.capacity.min(self.worker_limit * waves);
        'poll: loop {
            if let Some((id, event)) = completed.take() {
                #[cfg(not(windows))]
                {
                    self.workers[id].reader = None;
                }
                self.free.push(id);
                match event {
                    HttpEvent::Frame(session, frame) => return Ok((session, frame)),
                    HttpEvent::Finished(Some(session)) => {
                        self.park(session)?;
                        // A worker may have spent the original interval
                        // writing, particularly during a TLS handshake.
                        fast_until = Instant::now() + active_wait;
                    }
                    HttpEvent::Finished(None) => {}
                }
            }
            self.wake_idle(bytes);
            while !self.free.is_empty() {
                let session = match self.waiting.pop_front() {
                    Some(session) => {
                        // Count waiting time from accept or the first bytes
                        // of the next request, never the idle interval.
                        if session.expired(self.queue_time) {
                            return Ok((session, Err(503)));
                        }
                        let alone =
                            session.reused && self.waiting.is_empty() && self.idle.is_empty();
                        // Prioritize the next ready frame over speculative
                        // accepts. Keep a periodic accept for long pipelines.
                        let prefetch = !alone
                            && (!cfg!(windows) || !session.reused)
                            && self.waiting.len() + self.idle.len() + 1 < burst;
                        if prefetch || self.last_accept.elapsed() >= Duration::from_millis(1) {
                            if let Some(peer) = self.accept(transport, false)? {
                                self.waiting.push_back(peer);
                                self.track_queue();
                            }
                        }
                        session
                    }
                    None => {
                        // Give a lone recent writer a short chance to
                        // follow up. Use the original parking time so an
                        // idle socket cannot keep delaying the backlog.
                        let follow_up = self.idle.len() == 1
                            && (fair_accept
                                || (!self.streaming
                                    && self.free.len() == self.worker_limit
                                    && matches!(transport, Transport::Off)))
                            && self.idle[0].0.elapsed()
                                < Duration::from_micros(if fair_accept { 100 } else { 35 });
                        if follow_up || (self.idle.len() >= burst && Instant::now() < fast_until) {
                            break;
                        }
                        let block = self.free.len() == self.worker_limit && self.idle.is_empty();
                        let Some(session) = self.accept(transport, block)? else {
                            break;
                        };
                        session
                    }
                };
                if let Some(frame) = self.dispatch(session, buffers, bytes)? {
                    return Ok(frame);
                }
                // A deferred read must not starve ready keep-alive
                // peers or a worker that completed during the turn.
                if cfg!(windows) && !self.waiting.is_empty() {
                    completed = self.events.try_recv().ok();
                    continue 'poll;
                }
            }
            while self.free.is_empty()
                && self.waiting.len() + self.idle.len() < self.capacity
                && (self.waiting.len() + self.idle.len() < burst
                    || self.last_accept.elapsed() >= Duration::from_millis(1))
            {
                let Some(session) = self.accept(transport, false)? else {
                    break;
                };
                self.waiting.push_back(session);
                self.track_queue();
            }
            // Incoming connections and idle sockets do not signal the
            // worker channel. On Windows, avoid a coarse timed channel
            // wait during the first few milliseconds of a burst.
            let fast = !self.idle.is_empty() && Instant::now() < fast_until;
            let recent = cfg!(windows) && fast_until.elapsed() < Duration::from_millis(10);
            if !self.free.is_empty() && (fast || recent) {
                completed = self.events.try_recv().ok();
                if completed.is_none() {
                    if fast {
                        std::thread::yield_now();
                    } else {
                        std::thread::sleep(Duration::from_micros(100));
                    }
                }
                continue;
            }
            completed = match self.events.recv_timeout(Duration::from_millis(1)) {
                Ok(event) => Some(event),
                Err(mpsc::RecvTimeoutError::Timeout) => None,
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    return Err("HTTP workers stopped".into())
                }
            };
        }
    }
}
