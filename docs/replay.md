# Replay a run

A trace captures the order and values of console, clock, file and HTTP operations during one execution. Use a trace as a regression test when a change should preserve those observations.

With 1.2, use [`trace inspect`, `trace diff` and `trace verify`](1.2.md#inspect-a-session-without-running-the-program) for offline inspection. C11 and Rust exchange console, clock and file recordings. Network, task and server recordings require Rust. The version 1 format remains unchanged.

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
| `http.get`, `http.post` | Exact URL and request body, empty for GET | Response text, newline and status code |

Each argument is prefixed by its decimal UTF-8 byte length and a colon. A `+` introduces a successful result and a `-` introduces the error string. These values form a single payload encoded as described below. A different argument or operation stops replay even if the program never prints the result. Existing console and clock traces remain readable.

## File format and limits

The first line is `krygo-trace 1`. Each event occupies one line containing the event kind, a tab and the hexadecimal representation of the UTF-8 payload. A clock reading uses its decimal text as the payload. Successful completion writes an `end` record with an empty payload. A crash can leave a partial recording.

Recording uses exclusive file creation. On Unix the requested permissions are owner read and write. The default Git ignore rules exclude `*.ktr`. **Anyone with access to a trace can recover inputs, outputs, file data, URLs, request bodies, responses and errors.** Use fictional data. Never commit recordings containing secrets.

A passing replay establishes equality of the recorded effects for that run. It cannot inspect intermediate memory, step backward through instructions or reconstruct failed executions from incomplete traces. Replay still executes the current program. Use trusted code and traces.

## Tasks and native listeners

[Tasks](concurrency.md) recompute pure results. Side effects used to construct their arguments belong to the caller and appear in its normal event order.

`task::batch` and `task::try_map` record a `task.batch` header with the operation, item count and requested limit. Each started item contributes one `task.item` in input order. Inside each item, every event stores its kind, a tab, the UTF-8 byte count, a colon and its raw value. Nested batches use the same framing. Replay checks the header, reruns each worker using its own recorded events, and rejects changed arguments, missing events and unread data.

A finite [HTTP server](server.md) records `server.bind` with its address and request limit, `server.request` with a frame or a rejection status, and `server.reply` with the exact serialized response and delivery result. Effects performed by a handler appear between its request and reply. Replay reruns the handler, checks the generated response and never binds a port. HTTPS records the same application data after TLS decryption. Replay requires neither a certificate nor a private key. Use a positive request count when recording so the program can write its end marker. Keep requests with credentials, cookies or personal data out of recordings.
