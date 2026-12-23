# Replay a run

A trace captures the order and values of console, clock, file, environment and HTTP operations during one execution. Use a trace as a regression test when a change should preserve those observations.

Krygo 1.3 retains the version 1 format and the existing [inspect, diff and verify commands](1.2.md#inspect-a-session-without-running-the-program). C11 and Rust exchange console, clock and text file recordings. Network, task, environment, binary file, sleep and server operations require Rust.

```sh
krygo run examples/session.kg --record driver.ktr
krygo replay examples/session.kg driver.ktr
```

The second command compiles the current file. The executable reads saved inputs and timestamps, compares each output and echoes verified lines. It exits with status 1 on a mismatch. The original program can change between runs as long as the observed events agree.

A compiled Rust application supports the same operations directly. For a standalone C11 recorder add `--target host --with-replay` to the build command.

```sh
krygo build examples/session.kg -o session
./session --record session.ktr
./session --replay session.ktr
```

The [1.4 replay debugger](1.4.md#inspect-a-replay) supports breakpoints, stack and variable inspection, validated position checkpoints and launching at the first difference between two recordings.

## Reading an event number

For the session example, a successful trace contains the following operations.

| Event | Kind | Meaning |
| --- | --- | --- |
| 1 | `out` | The prompt |
| 2 | `in` | The typed name |
| 3 | `clock` | A Unix timestamp in milliseconds |
| 4 | `out` | The greeting |
| 5 | `out` | The timestamp message |

A changed greeting produces `output mismatch at event 4`. Removing the input call produces a mismatch at event 2, when the program requests a clock reading. A successful replay needs an explicit end marker and no trailing data.

## Pause at a particular effect

```sh
krygo replay examples/session.kg driver.ktr --until 3
krygo replay examples/session.kg driver.ktr --step
krygo replay examples/session.kg driver.ktr --target host --step --until 4
./session --replay session.ktr --step
```

`--until N` checks events 1 through N and stops immediately after event N. In the first example the program prints its prompt, consumes the recorded name and reads the saved timestamp. It never prints the greeting. A mismatched output or argument at the selected event still fails. N must be a positive decimal integer. A target beyond the final event exits with an error.

`--step` pauses **before** each top-level event. The prompt on standard error shows the event number, expected kind and line and column in the current program when available. The recording itself contains no source locations. Standard input now supplies debugger commands, and the program's `input()` still gets its data from the trace.

| Command | Action |
| --- | --- |
| Enter | Execute and check one event |
| `c` then Enter | Continue to the end or the selected limit |
| `q` then Enter | Quit before executing the displayed event |

An unexpected end of command input fails the run. A worker's `task.item` and its nested checks form one step. Quitting or reaching the limit exits successfully with **partial replay** on standard error. Only a full run checks the terminator and prints **replay verified**. Use a full replay in CI. The program still echoes verified console output, which can contain private data.

## Inspect and share a recording

These commands validate the complete trace without compiling the application or accessing any of its grants.

```sh
krygo trace stats driver.ktr
krygo trace timeline driver.ktr --from 2 --limit 3
krygo trace timeline driver.ktr --json
krygo trace export driver.ktr --redacted -o driver-report.json
```

`stats` groups top-level events by kind. `timeline` lists them in replay order. Both accept `--json`. The timeline uses one-based event numbers and optional positive `--from` and `--limit` values. A page covers the requested rows and retains the totals for the whole recording. The end marker is excluded.

| Field | Meaning |
| --- | --- |
| `events` | Top-level event count |
| `bytes` | UTF-8 payload size before hex encoding, including any length prefixes and worker frames |
| `errors` | Number of recorded `-` results, including failures in nested tasks |
| `nested` | Events inside worker frames, including nested batches |

`export` requires `--redacted`. It produces a version 1 `krygo-redacted` JSON report containing totals, a `kinds` array and the complete `timeline`. Omit `-o FILE` to print JSON to standard output. File output requires a new path. Reports omit arguments, values, source paths and error text and cannot be replayed. Review event order, error counts and sizes before sharing because these can still reveal usage patterns.

In VS Code, right-click a `.ktr` file and choose **Krygo: View Recording Timeline (Redacted)** to view the distribution by kind and jump to an event number. Each page contains up to 250 events. The extension uses the local compiler and needs a trusted workspace.

## Files and network

Record a Vértice session in a fresh directory.

```sh
mkdir saves
krygo run examples/vertice --allow-read saves --allow-write saves --record cup.ktr < examples/vertice/season.txt
krygo replay examples/vertice cup.ktr
```

The first command that runs Krygo writes `saves/profile.json`. The replay accepts no grants. It checks every requested path, URL and payload, including unsuccessful calls. It does not need the original data directory, the HTTP server or curl. The CLI still reads the source files and trace and invokes the native compiler. Verified console output is printed again.

| Event | Checked arguments | Recorded success |
| --- | --- | --- |
| `fs.read` | Relative path | File text |
| `fs.exists` | Relative path | `true` or `false` |
| `fs.write`, `fs.create` | Relative path and complete text | Empty acknowledgment. The argument determines the byte count. |
| `bytes.read` | Relative path | File bytes in lowercase hexadecimal |
| `bytes.write` | Relative path and bytes in lowercase hexadecimal | Empty acknowledgment |
| `env.get` | Variable name | Environment value |
| `time.sleep` | Duration in milliseconds | Empty acknowledgment. Replay skips the sleep. |
| `http.get`, `http.post` | Exact URL and request body, empty for GET | Response text, newline and status code |

Each argument is prefixed by its decimal UTF-8 byte length and a colon. A `+` introduces a successful result and a `-` introduces the error string. These values form a single payload encoded as described below. A different argument or operation stops replay even if the program never prints the result. Existing console and clock traces remain readable.

## File format and limits

The first line is `krygo-trace 1`. Each event occupies one line containing the event kind, a tab and the hexadecimal representation of the UTF-8 payload. A clock reading uses its decimal text as the payload. Successful completion writes an `end` record with an empty payload. A crash can leave a partial recording.

Recording uses exclusive file creation. On Unix the requested permissions are owner read and write. The default Git ignore rules exclude `*.ktr`. **Anyone with access to a trace can recover inputs, outputs, environment values, file data, URLs, request bodies, responses and errors.** Use fictional data. Never commit recordings containing secrets.

A passing replay establishes equality of the recorded effects for that run. It cannot inspect intermediate memory, step backward through instructions or reconstruct failed executions from incomplete traces. Replay still executes the current program. Use trusted code and traces.

## Tasks and native listeners

[Tasks](concurrency.md) recompute pure results. Side effects used to construct their arguments belong to the caller and appear in its normal event order.

`task::batch`, `task::try_map`, `task::batch_until` and `task::batch_timeout` record a `task.batch` header with the operation, item count and requested limit. Timed batches also store their timeout and replay `task.deadline` checks between waves. Each started item contributes one `task.item` in input order. Inside each item, every event stores its kind, a tab, the UTF-8 byte count, a colon and its raw value. Nested batches use the same framing. Replay checks the header, reruns each worker using its own recorded events, and rejects changed arguments, missing events and unread data. Timed worker polls use `task.cancelled` and handler polls use `server.cancelled`.

A finite [HTTP server](server.md) records `server.bind` with its address and request limit, `server.request` with a frame or a rejection status, and `server.reply` with the exact serialized response and delivery result. Effects performed by a handler appear between its request and reply. Replay reruns the handler, checks the generated response and never binds a port. HTTPS records the same application data after TLS decryption. Replay requires neither a certificate nor a private key. Use a positive request count when recording so the program can write its end marker. Keep requests with credentials, cookies or personal data out of recordings.
