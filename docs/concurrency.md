# Concurrent tasks

Use `std::task` for independent calculations. The compiler checks the types and effects of workers before emitting native code. A worker is a named Krygo function with a result. Use `spawn` and `map` for pure computation. Use `batch` and `try_map` for bounded groups that may need access to the clock, files or network.

```rust
import std::task

fn square(x: Int) -> Int {
    return x * x
}

fn main() uses Console {
    let a: Task<Int> = task::spawn(square(4))
    let b = task::spawn(square(5))
    let total = task::join(a) + task::join(b)
    print(total)
}

test "parallel map" {
    let scores = task::map([3, 2, 1], square)
    assert_eq(scores, [9, 4, 1])
}
```

| Operation | Meaning |
| --- | --- |
| `task::spawn(f(args))` | Evaluate arguments left to right on the caller and start the pure function with those values. The result is an opaque `Task<T>`. |
| `task::join(job)` | Wait for the result of type `T`. A later join returns the cached value. Copies of the handle refer to the same task. |
| `task::map(items, f)` | Apply a named, non-generic `fn f(T) -> U` to a `List<T>`. The result is a `List<U>` in input order. An empty input returns an empty list. |

Workers receive snapshots of their arguments, including lists and maps. A generic function call can be spawned when its types can be inferred or explicitly supplied to the worker. The final handle waits for unfinished work when it leaves scope. Comparing handles checks task identity. Use `Result` for recoverable failures. Assertions and arithmetic traps still stop the application.

## Cooperative cancellation

`task::cancel(job)` sets a shared flag and returns immediately. A spawned worker polls `task::cancelled()` and decides when and what to return. Inside a timed batch the same operation reports deadline expiry. Outside these workers the flag is false. Copies of the same handle share the flag and result. Cancellation does not preempt a running operation. Keep a normal completion path for inline execution. This flag depends on scheduling, so use deterministic inputs for replay. See the [bounded example](1.2.md#cancel-a-worker-cooperatively).

Cancellation propagates from a spawned task to its descendants, including children started after the request and nested map workers. It leaves parents and siblings alone. The worker decides how to finish. Dropping the last handle still waits for the worker.

Use [`std::sync`](services14.md#grouped-tasks) for a group of handles with the same result type.

| Operation | Meaning |
| --- | --- |
| `sync::join_all(jobs)` | Join every handle and return a `List<T>` in input order. Cached results can be joined again. |
| `sync::cancel_all(jobs)` | Signal all handles before releasing any of them. Returns `Unit`. |
| `sync::cancel_and_join(jobs)` | Signal the entire group, then join it in input order. The list contains each worker's actual return value. |

## Scheduling and replay

The runtime limits concurrent background workers to the available CPU count clamped to 2 through 32. `map` groups the input into at most that many chunks. A nested spawn with no slot runs on the submitting thread. Small jobs can cost more to schedule than to run directly.

Workers passed to `spawn` and `map` cannot ask for console, clock, disk or network effects. For example, `task::spawn(score(input()))` reads on the caller before starting `score`. The caller must declare `Console`. A worker that calls `input` itself fails validation. Handle console I/O on the caller. A replay reuses recorded effects and runs the pure computations again. There is no thread schedule in the trace.

Run `krygo test examples/tasks.kg` for repeated joins and argument isolation. The [scoring library](../examples/scoring/lib.kg) uses `map` across imported modules.

## Batches with effects

`task::batch(items, limit, worker)` returns a list in input order. A worker accepts one element and returns one value. It must be a named function without type parameters. It may declare `Clock`, `FileRead` and `Network` if its caller also declares them. The runtime passes through the caller's read directory, exact outbound origins and [method restrictions](stdlib.md#outbound-requests). Workers cannot declare `Console`, `Env`, `FileWrite`, `Foreign` or `Listen`.

`task::try_map(items, limit, worker)` takes a worker returning `Result<T, E>` and produces `Result<List<T>, E>`. The runtime clamps the limit to 1 through 32, starts one group at a time and joins every operation in that group. If several operations fail, the first error in input order wins. No later group starts. Use `batch` with a fallible worker to collect all results instead.

Live network requests can reach a service in any order. A worker can make POST requests. Already started requests run to completion, and their external effects cannot be rolled back. Prefer independent operations. Use a limit of one for sequential access. The global worker budget still applies across nested batches.

Try the [file example](../examples/batch.kg) from the repository root in a POSIX shell.

```sh
mkdir scores
printf 'Blue 68\n' > scores/blue.txt
printf 'Red 61\n' > scores/red.txt
krygo run examples/batch.kg --allow-read scores --record scores.ktr
krygo replay examples/batch.kg scores.ktr
```

Both runs print `Blue 68` followed by `Red 61`. Replay verifies per-item events in input order without reading the files. Changing the requested limit or a recorded file path causes a mismatch. See the [trace format](replay.md#tasks-and-native-listeners).

## Cancellation and deadlines for batches

`task::batch_until(items, limit, worker)` takes a worker returning `Option<U>`. It produces `Some(List<U>)` in input order when every item succeeds. A worker can cancel the remaining groups by returning `None`. All jobs in its current group finish, then the caller receives `None`. Use `try_map` to retain an error value.

`task::batch_timeout(items, limit, ms, worker)` requires `Clock` in the caller and returns `Result<List<U>, String>`. One monotonic deadline covers all groups. The runtime checks it before starting work and after each group, including the final group. A negative duration returns an error. Zero expires immediately. The caller gets `Err("batch deadline exceeded")` on expiry.

```rust
import std::task
import std::time

fn checked_square(n: Int) -> Option<Int> {
    if n < 0 {
        return None
    }
    return Some(n * n)
}

fn score(n: Int) -> Int {
    if task::cancelled() {
        return 0
    }
    return n * n
}

fn main() uses Clock {
    assert_eq(task::batch_until([1, -2, 3], 2, checked_square), None)
    let budget = time::seconds(5).unwrap_or(0)
    let result = task::batch_timeout([1, 2, 3], 2, budget, score)
    assert_eq(result, Ok([1, 4, 9]))
}
```

Inside a timed worker, poll `task::cancelled()` between units of work to exit early. The runtime waits for the current group, so a blocked call or a worker that ignores cancellation can outlast the budget. No later group starts after expiry. Completed external effects remain in place. The same worker effects and concurrency limits apply as for `batch`.

A trace records the operation, input count, requested limit, timeout, deadline checks and timed worker polls. Replay follows these recorded decisions, including when the original request timed out, without reading a live clock or sleeping. Avoid polling in a tight loop when recording because each poll adds an event.
