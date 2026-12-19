// A process-wide budget bounds nested spawns. When all slots are occupied,
// run the child inline instead of blocking a worker on the pool it belongs to.
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc, Mutex, OnceLock,
};
use std::thread::JoinHandle;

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
struct TaskState<T> {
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
fn spawn_task<T: Send + 'static>(
    work: impl FnOnce(&Runtime) -> T + Send + 'static,
) -> Data_Task<T> {
    let result = if let Some(permit) = Permit::reserve() {
        Work::Running(
            std::thread::Builder::new()
                .name("krygo-task".into())
                .spawn(move || {
                    let _slot = permit;
                    work(&Runtime::worker())
                })
                .unwrap_or_else(|e| fail(format!("cannot start task: {e}"))),
        )
    } else {
        Work::Ready(work(&Runtime::worker()))
    };
    Data_Task(Arc::new(TaskState {
        work: Mutex::new(Some(result)),
    }))
}
impl Runtime {
    // Workers have no live capabilities and never read the parent event stream.
    fn worker() -> Self {
        Self {
            trace: RefCell::new(Trace::Live),
            index: Cell::new(0),
            read_root: None,
            write_root: None,
            origins: vec![],
            listeners: vec![],
            recording: None,
        }
    }
    fn task_join<T: Clone>(&self, task: Data_Task<T>) -> T {
        let mut slot = task.0.work.lock().unwrap();
        let result = match slot.take().unwrap() {
            Work::Running(handle) => complete(handle),
            Work::Ready(value) => value,
        };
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
    let rt = Runtime::worker();
    let mut output = Vec::with_capacity(size);
    for job in jobs {
        output.extend(rt.task_join(job))
    }
    output
}
