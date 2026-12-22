// Keep handlers, authority and replay on the caller thread. Each socket has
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
type HttpFrame = Result<(String, Data_HttpRequest), u16>;
enum HttpJob {
    Read(HttpSession),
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
                while let Ok(job) = input.recv() {
                    let event = match job {
                        HttpJob::Read(mut session) => {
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
    free: Vec<usize>,
    events: Receiver<(usize, HttpEvent)>,
    waiting: VecDeque<HttpSession>,
    idle: VecDeque<(Instant, HttpSession)>,
    capacity: usize,
    idle_time: Duration,
    extended: bool,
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
        extended: bool,
        live: bool,
    ) -> io::Result<Self> {
        socket.set_nonblocking(true)?;
        let (tx, events) = mpsc::sync_channel(workers);
        let mut pool = Self {
            listener: RequestListener::new(socket, false),
            workers: Vec::new(),
            free: (0..workers).collect(),
            events,
            waiting: VecDeque::new(),
            idle: VecDeque::new(),
            capacity,
            idle_time,
            last_accept: Instant::now(),
            #[cfg(windows)]
            stop_reading: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            extended,
        };
        for id in 0..workers {
            pool.workers
                .push(HttpWorker::start(id, tx.clone(), extended, live)?);
        }
        Ok(pool)
    }

    fn submit(&mut self, job: HttpJob) -> Result<(), String> {
        let worker = &mut self.workers[self.free.pop().unwrap()];
        #[cfg(not(windows))]
        if let HttpJob::Read(session) = &job {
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
                    if io.remaining().is_ok() {
                        if let Ok(size) = io.socket.read(bytes) {
                            session.carry.extend_from_slice(&bytes[..size]);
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
        self.submit(HttpJob::Read(session))?;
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

    fn park(&mut self, mut session: HttpSession) -> Result<(), String> {
        // A returning worker is free. If the FIFO is full dispatch the
        // oldest request before parking this peer. Only idle peers can
        // be evicted, never a request buffered in the pipeline.
        if self.waiting.len() == self.capacity {
            let oldest = self.waiting.pop_front().unwrap();
            self.submit(HttpJob::Read(oldest))?;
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
        Ok(())
    }

    fn wake_idle(&mut self, bytes: &mut [u8; 4096]) {
        // Rotate a bounded batch so a burst of N peers does not require
        // N socket probes for every dispatched response.
        for _ in 0..self.idle.len().min(8) {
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
        let _ = stream.socket.set_nodelay(true);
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
        let active_wait = if cfg!(windows) {
            Duration::from_millis(2)
        } else {
            Duration::from_micros(250)
        };
        let mut fast_until = Instant::now() + active_wait;
        let mut completed = self.events.try_recv().ok();
        // Avoid opening the whole backlog before serving ready clients.
        // Prefetch up to four waves of work, then give waiting requests
        // priority. New clients still get turns during long pipelines.
        let burst = self.capacity.min(self.workers.len() * 4);
        loop {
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
                        let alone =
                            session.reused && self.waiting.is_empty() && self.idle.is_empty();
                        if (!alone && self.waiting.len() + self.idle.len() + 1 < burst)
                            || self.last_accept.elapsed() >= Duration::from_millis(1)
                        {
                            if let Some(peer) = self.accept(transport, false)? {
                                self.waiting.push_back(peer);
                            }
                        }
                        session
                    }
                    None => {
                        if self.idle.len() >= burst && Instant::now() < fast_until {
                            break;
                        }
                        let block = self.free.len() == self.workers.len() && self.idle.is_empty();
                        let Some(session) = self.accept(transport, block)? else {
                            break;
                        };
                        session
                    }
                };
                if let Some(frame) = self.dispatch(session, buffers, bytes)? {
                    return Ok(frame);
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
            }
            if !self.free.is_empty() && !self.idle.is_empty() && Instant::now() < fast_until {
                completed = self.events.try_recv().ok();
                if completed.is_none() {
                    std::thread::yield_now();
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
