// A process-wide budget bounds nested spawns. When all slots are occupied,
// run the child inline instead of blocking a worker on the pool it belongs to.
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc, Mutex, OnceLock,
};
use std::thread::JoinHandle;

// The timed batch owns one monotonic budget for all of its waves. During
// replay the trace supplies every decision, including polls inside workers.
#[derive(Clone, Copy)]
struct TaskDeadline {
    start: Option<std::time::Instant>,
    duration: std::time::Duration,
}
type WorkerDeadline = Option<TaskDeadline>;

impl TaskDeadline {
    fn expired(self, rt: &Runtime, kind: &str) -> bool {
        let elapsed = || self.start.unwrap().elapsed() >= self.duration;
        if matches!(*rt.trace.borrow(), Trace::Live) {
            return elapsed();
        }
        let value = rt.event(kind, || elapsed().to_string());
        let expired = value
            .parse()
            .unwrap_or_else(|_| fail("invalid task deadline event"));
        rt.completed();
        expired
    }
}

static ACTIVE_TASKS: AtomicUsize = AtomicUsize::new(0);
fn worker_budget() -> usize {
    static LIMIT: OnceLock<usize> = OnceLock::new();
    *LIMIT.get_or_init(|| {
        std::thread::available_parallelism()
            .map_or(2, usize::from)
            .clamp(2, 32)
    })
}
struct Permit;
impl Permit {
    fn reserve() -> Option<Self> {
        ACTIVE_TASKS
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| {
                (n < worker_budget()).then_some(n + 1)
            })
            .ok()
            .map(|_| Permit)
    }
}
impl Drop for Permit {
    fn drop(&mut self) {
        ACTIVE_TASKS.fetch_sub(1, Ordering::Relaxed);
    }
}

enum Work<T> {
    Running(JoinHandle<T>),
    Ready(T),
}
// Cancellation follows the spawn tree down, never from a child to a
// sibling. Keep a strong reference so a returned task retains its ancestry.
type CancelToken = Arc<TaskCancellation>;
struct TaskCancellation {
    requested: std::sync::atomic::AtomicBool,
    parent: Option<CancelToken>,
}
impl TaskCancellation {
    fn cancelled(&self) -> bool {
        let mut token = self;
        loop {
            if token.requested.load(Ordering::Acquire) {
                return true;
            }
            match token.parent.as_deref() {
                Some(parent) => token = parent,
                None => return false,
            }
        }
    }
}
thread_local! {static CANCELLATION:RefCell<Option<CancelToken>>=const{RefCell::new(None)};}
struct TaskState<T> {
    cancel: CancelToken,
    work: Mutex<Option<Work<T>>>,
}
fn complete<T>(handle: JoinHandle<T>) -> T {
    handle.join().unwrap_or_else(|_| fail("task worker failed"))
}
impl<T> Drop for TaskState<T> {
    fn drop(&mut self) {
        if let Some(Work::Running(handle)) = self.work.get_mut().unwrap().take() {
            complete(handle);
        }
    }
}

#[derive(Clone)]
struct Data_Task<T>(Arc<TaskState<T>>);
impl<T> PartialEq for Data_Task<T> {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
impl<T> Debug for Data_Task<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Task")
    }
}
fn schedule<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Work<T> {
    if let Some(permit) = Permit::reserve() {
        Work::Running(
            std::thread::Builder::new()
                .name("krygo-task".into())
                .spawn(move || {
                    let _slot = permit;
                    work()
                })
                .unwrap_or_else(|e| fail(format!("cannot start task: {e}"))),
        )
    } else {
        Work::Ready(work())
    }
}
impl<T> Work<T> {
    fn wait(self) -> T {
        match self {
            Work::Running(handle) => complete(handle),
            Work::Ready(value) => value,
        }
    }
}
fn task_scope<T>(signal: Option<CancelToken>, work: impl FnOnce() -> T) -> T {
    // A nested task can run inline when the process budget is exhausted.
    let previous = CANCELLATION.replace(signal);
    let result = work();
    CANCELLATION.set(previous);
    result
}

fn spawn_task<T: Send + 'static>(
    work: impl FnOnce(&Runtime) -> T + Send + 'static,
) -> Data_Task<T> {
    let cancel = Arc::new(TaskCancellation {
        requested: Default::default(),
        parent: CANCELLATION.with_borrow(Clone::clone),
    });
    let signal = cancel.clone();
    let result = schedule(move || task_scope(Some(signal), || work(&Runtime::live())));
    Data_Task(Arc::new(TaskState {
        cancel,
        work: Mutex::new(Some(result)),
    }))
}
impl Runtime {
    fn task_cancel<T>(&self, task: Data_Task<T>) {
        task.0.cancel.requested.store(true, Ordering::Release);
    }
    fn task_cancelled(&self) -> bool {
        if let Some(deadline) = self.deadline {
            return deadline.expired(self, "task.cancelled");
        }
        CANCELLATION.with_borrow(|flag| flag.as_ref().is_some_and(|x| x.cancelled()))
    }

    fn sync_cancel_all<T>(&self, tasks: Vec<Data_Task<T>>) {
        // Signal the whole group before dropping even the first handle.
        for task in &tasks {
            task.0.cancel.requested.store(true, Ordering::Release);
        }
    }
    fn sync_join_all<T: Clone>(&self, tasks: Vec<Data_Task<T>>) -> Vec<T> {
        tasks.into_iter().map(|task| self.task_join(task)).collect()
    }
    fn sync_cancel_and_join<T: Clone>(&self, tasks: Vec<Data_Task<T>>) -> Vec<T> {
        self.sync_cancel_all(tasks.clone());
        self.sync_join_all(tasks)
    }

    fn testing_cases(&self, results: Vec<bool>) -> Result<i64, String> {
        match results.iter().position(|ok| !ok) {
            Some(index) => Err(format!("case {} failed", index + 1)),
            None => Ok(results.len() as i64),
        }
    }
    fn task_join<T: Clone>(&self, task: Data_Task<T>) -> T {
        let mut slot = task.0.work.lock().unwrap();
        let result = slot.take().unwrap().wait();
        let returned = result.clone();
        *slot = Some(Work::Ready(result));
        returned
    }
}

fn parallel_map<T: Send + 'static, U: Clone + Send + 'static>(
    items: Vec<T>,
    worker: fn(&Runtime, T) -> U,
) -> Vec<U> {
    let size = items.len();
    let width = size.div_ceil(worker_budget()).max(1);
    let mut jobs = Vec::new();
    let mut input = items.into_iter();
    while input.len() > 0 {
        let chunk: Vec<T> = input.by_ref().take(width).collect();
        jobs.push(spawn_task(move |rt| {
            chunk.into_iter().map(|v| worker(rt, v)).collect::<Vec<U>>()
        }));
    }
    let rt = Runtime::live();
    let mut output = Vec::with_capacity(size);
    for job in jobs {
        output.extend(rt.task_join(job))
    }
    output
}

impl Runtime {
    fn batch_worker(&self, deadline: WorkerDeadline) -> Runtime {
        let mut child = Runtime::live();
        child.deadline = deadline;
        child.read_root = self.read_root.clone();
        child.origins = self.origins.clone();
        child.recording = self.recording.clone();
        let replay = match &*self.trace.borrow() {
            Trace::Live => return child,
            Trace::Record(_) | Trace::Capture(_) => false,
            Trace::Replay(_) | Trace::Playback { .. } => true,
        };
        *child.trace.get_mut() = if replay {
            Trace::Playback {
                data: self.event("task.item", || unreachable!()),
                offset: 0,
            }
        } else {
            Trace::Capture(String::new())
        };
        child
    }

    fn worker_log(self) -> Option<String> {
        match self.trace.into_inner() {
            Trace::Live => None,
            Trace::Capture(log) => Some(log),
            Trace::Playback { data, offset } => {
                if offset != data.len() {
                    fail("unused events in worker trace")
                }
                None
            }
            _ => unreachable!(),
        }
    }

    fn task_batch<T: Send + 'static, U: Send + 'static>(
        &self,
        items: Vec<T>,
        limit: i64,
        worker: fn(&Runtime, T) -> U,
    ) -> Vec<U> {
        self.task_waves(
            items,
            limit,
            worker,
            "batch",
            None,
            Ok::<_, std::convert::Infallible>,
        )
        .unwrap()
    }

    fn task_try_map<T: Send + 'static, U: Send + 'static, E: Send + 'static>(
        &self,
        items: Vec<T>,
        limit: i64,
        worker: fn(&Runtime, T) -> Result<U, E>,
    ) -> Result<Vec<U>, E> {
        self.task_waves(
            items,
            limit,
            worker,
            "try_map",
            None,
            std::convert::identity,
        )
    }

    fn task_batch_until<T: Send + 'static, U: Send + 'static>(
        &self,
        items: Vec<T>,
        limit: i64,
        worker: fn(&Runtime, T) -> Option<U>,
    ) -> Option<Vec<U>> {
        self.task_waves(items, limit, worker, "batch_until", None, |value| {
            value.ok_or(())
        })
        .ok()
    }

    fn task_batch_timeout<T: Send + 'static, U: Send + 'static>(
        &self,
        items: Vec<T>,
        limit: i64,
        ms: i64,
        worker: fn(&Runtime, T) -> U,
    ) -> Result<Vec<U>, String> {
        if ms < 0 {
            return Err("negative batch timeout".into());
        }
        self.task_waves(
            items,
            limit,
            worker,
            "batch_timeout",
            Some((ms, "batch deadline exceeded".into())),
            Ok,
        )
    }

    // Logical wave boundaries must not depend on the number of CPUs. Join
    // the entire wave before returning an error, even when its first job fails.
    fn task_waves<T: Send + 'static, U: Send + 'static, V, E>(
        &self,
        items: Vec<T>,
        limit: i64,
        worker: fn(&Runtime, T) -> U,
        operation: &str,
        timeout: Option<(i64, E)>,
        unpack: fn(U) -> Result<V, E>,
    ) -> Result<Vec<V>, E> {
        let width = limit.clamp(1, 32) as usize;
        let mut header = format!("{operation}:{}:{limit}", items.len());
        let deadline = timeout.as_ref().map(|(ms, _)| {
            write!(header, ":{ms}").unwrap();
            let replay = matches!(
                *self.trace.borrow(),
                Trace::Replay(_) | Trace::Playback { .. }
            );
            TaskDeadline {
                start: (!replay).then(std::time::Instant::now),
                duration: std::time::Duration::from_millis(*ms as u64),
            }
        });
        if self.event("task.batch", || header.clone()) != header {
            self.replay_mismatch(format_args!(
                "task batch arguments changed at event {}",
                self.index.get()
            ))
        }
        self.completed();
        let mut results = Vec::with_capacity(items.len());
        let mut input = items.into_iter();
        loop {
            if deadline.is_some_and(|d| d.expired(self, "task.deadline")) {
                return Err(timeout.unwrap().1);
            }
            if input.len() == 0 {
                return Ok(results);
            }
            let mut jobs = Vec::with_capacity(width.min(input.len()));
            for item in input.by_ref().take(width) {
                let child = self.batch_worker(deadline);
                let signal = CANCELLATION.with_borrow(Clone::clone);
                let job = schedule(move || {
                    let value = task_scope(signal, || worker(&child, item));
                    (value, child.worker_log())
                });
                // A step includes the worker and all its nested replay checks.
                if self.until != 0 || self.step.get() {
                    jobs.push(Work::Ready(job.wait()));
                    self.completed();
                } else {
                    jobs.push(job);
                }
            }
            let mut error = None;
            for job in jobs {
                let (value, log) = job.wait();
                if let Some(events) = log {
                    self.event("task.item", || events);
                }
                if error.is_none() {
                    match unpack(value) {
                        Ok(v) => results.push(v),
                        Err(e) => error = Some(e),
                    }
                }
            }
            if let Some(e) = error {
                return Err(e);
            }
        }
    }
}
