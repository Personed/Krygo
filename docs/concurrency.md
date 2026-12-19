# Concurrent tasks

Use `std::task` for independent calculations. The compiler checks the types and effects of workers before emitting native code. A worker is a named Krygo function with a result and no declared effects.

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

## Scheduling and replay

The runtime limits concurrent background workers to the available CPU count clamped to 2 through 32. `map` groups the input into at most that many chunks. A nested spawn with no slot runs on the submitting thread. Small jobs can cost more to schedule than to run directly.

Workers cannot ask for console, clock, disk or network effects. For example, `task::spawn(score(input()))` reads on the caller before starting `score`. The caller must declare `Console`. A worker that calls `input` itself fails validation. Handle I/O around the computation on the caller. A replay reuses recorded effects and runs the pure computations again. There is no thread schedule in the trace.

Run `krygo test examples/tasks.kg` for repeated joins and argument isolation. The [scoring library](../examples/scoring/lib.kg) uses `map` across imported modules.
