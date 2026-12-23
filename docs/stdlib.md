# Standard library

Use `import std::text` and call `text::upper("Krygo")`. A module can have a local alias, as in `import std::fs as files`. Each source file declares its own imports. The compiler checks arity, types and transitive effects before generating native code.

## New in 1.4

[Services and standard modules](services14.md) covers deterministic samples and identifiers with `std::random` and `std::uuid`, text processing with `std::regex`, `std::csv` and `std::url`, parameterized tests with `std::testing` and task groups with `std::sync`.

## Parallel work and HTTP services

- [`std::task`](concurrency.md) provides `spawn`, `cancel`, `cancelled`, `join`, ordered parallel `map` and the effect-aware `batch`, `try_map`, `batch_until` and `batch_timeout` operations. `Task<T>` values represent computations that return `T`.
- [`std::http` as a server](server.md) provides `serve`, `serve_keep_alive`, `serve_parallel` and `serve_stream` plus `text`, `html` and `json` response builders. Inbound sockets require `Listen` and `--allow-listen IP:PORT`. See [the client section](#http) for outbound requests.

The 1.3 additions below run on the default Rust backend. Try the [standard library example](../examples/standard.kg) with `krygo test examples/standard.kg`. Pure operations work inside tests.

## Time

| Function | Result |
| --- | --- |
| `time::now_ms()` | Unix milliseconds as an `Int`, like the built-in `now_ms()`. Requires `Clock`. |
| `time::seconds(n)`, `time::minutes(n)` | `Option<Int>` with the duration in milliseconds. Negative inputs and overflow return `None`. |
| `time::iso8601(ms)` | `Option<String>` in UTC with millisecond precision. Years 0001 through 9999 are supported. |
| `time::sleep_ms(ms)` | `Result<Int, String>` with the requested duration, or an error for negative input. Requires `Clock`. |

`time::iso8601(-1)` returns `Some("1969-12-31T23:59:59.999Z")`. The wall clock may move backwards. Use [timed batches](concurrency.md#cancellation-and-deadlines-for-batches) for a monotonic budget across workers. Sleeping blocks the calling thread and may take longer than requested. Replay verifies the requested duration and skips the wait.

## Environment and structured logs

`env::get(name)` requires `uses Env` and returns `Result<String, String>`. Each `--allow-env KEY` grants one name. Spell the name exactly, including case, even on Windows. Names begin with an ASCII letter or underscore, followed by ASCII letters, digits or underscores. The runtime rejects malformed grants. A missing grant, unset variable or non-Unicode value returns an error. Empty values are valid strings.

`log::info(message, fields)`, `log::warn(message, fields)` and `log::error(message, fields)` require `Console` and return `Unit`. Each writes one JSON line to standard output with `level`, `message` and `fields`. Pass a `Map<String, String>` or `{}` for fields. Keys are sorted and strings escaped. Keep each encoded line within the 1 MiB JSON limit. Oversized records stop the program.

```rust
import std::env
import std::log

fn main() uses Env, Console {
    let label = env::get("KRYGO_LABEL").unwrap_or("local")
    log::info("Service started", {"label": label})
}
```

Run with `krygo run main.kg --allow-env KRYGO_LABEL` to read an existing label. Without a grant the program prints `{"fields":{"label":"local"},"level":"info","message":"Service started"}`.

**Keep secrets out of recordings.** A trace contains environment lookup results, logged output, file contents and HTTP headers. Replay supplies recorded environment values without live grants. Use fictional credentials when recording.

## Portable paths

These functions work lexically on relative paths, without inspecting files or acquiring grants. They accept both slash styles as separators and produce forward slashes on every platform. Repeated separators and `.` are collapsed. A `..` removes one component. The relative root is `.`.

| Function | Result |
| --- | --- |
| `path::normalize(name)` | `Result<String, String>` with the normalized relative path |
| `path::join(base, child)` | `Result<String, String>` with the normalized combination |
| `path::parent(name)`, `path::file_name(name)` | `Option<String>` with the parent or final component, absent for invalid paths or the relative root |
| `path::extension(name)` | `Option<String>` after the last dot in the final component. A leading dot alone gives no extension. |

`path::join("docs/old", "../new")` yields `Ok("docs/new")`. Absolute, drive and UNC paths, traversal above the root, reserved Windows device names, control characters and invalid portable characters are rejected. A joined path can leave the base directory while remaining inside the relative root. File operations independently check the runtime grant and reject links.

## Bytes and encoding

A byte buffer is a `List<Int>` of values from 0 through 255. Every conversion taking a buffer returns an error on an invalid element. The [file operations](#files) include raw binary reads and writes.

| Function | Result |
| --- | --- |
| `bytes::length(data)` | `Result<Int, String>` with the number of validated bytes |
| `encoding::to_utf8(text)` | `List<Int>` of UTF-8 bytes |
| `encoding::from_utf8(data)` | `Result<String, String>` after strict UTF-8 validation |
| `encoding::to_hex(data)`, `encoding::to_base64(data)` | `Result<String, String>` with lowercase hex or padded standard Base64 |
| `encoding::from_hex(text)`, `encoding::from_base64(text)` | `Result<List<Int>, String>` with the decoded bytes |

Hex accepts either case and requires pairs of digits. Base64 rejects whitespace, URL-safe digits, missing or misplaced padding and nonzero unused bits. For example, `encoding::to_base64([0, 127, 128, 255])` returns `Ok("AH+A/w==")`.

## Text and math

These operations can run inside pure tests. The [data example](../examples/data.kg) uses them with JSON.

| Function | Result |
| --- | --- |
| `text::upper(s)`, `text::lower(s)` | Unicode case conversion |
| `text::contains(s, part)`, `text::starts_with(s, part)`, `text::ends_with(s, part)` | `Bool` for an exact substring, prefix or suffix |
| `text::replace(s, from, to)` | A string with all matches replaced |
| `text::join(parts, separator)` | One string from a `List<String>` |
| `text::lines(s)` | A `List<String>` split on LF or CRLF, excluding the final terminator |
| `math::min(a, b)`, `math::max(a, b)` | Smaller or larger `Int` |
| `math::abs(n)` | `Option<Int>`, absent for the minimum signed integer |
| `math::clamp(n, low, high)` | `Option<Int>`, absent if `low > high` |
| `math::sqrt(x)` | `Option<Float>`, absent for negative or non-finite inputs |

## JSON

`Json` is a value type with `Json::Null`, `Json::Bool(Bool)`, `Json::Int(Int)`, `Json::Float(Float)`, `Json::String(String)`, `Json::Array(List<Json>)` and `Json::Object(Map<String, Json>)`. Use `match` to examine any variant.

```rust
import std::json

fn encode(name: String, score: Int) -> Result<String, String> {
    return json::stringify(Json::Object({
        "driver": Json::String(name),
        "score": Json::Int(score)
    }))
}

test "ordered fields and typed lookup" {
    let data = encode("Bia", 25).unwrap_or("")
    let doc = json::parse(data).unwrap_or(Json::Null)
    assert_eq(json::field(doc, "score"), Some(Json::Int(25)))
    assert_eq(json::field(doc, "missing"), None)
}
```

| Function | Result |
| --- | --- |
| `json::parse(raw: String)` | `Result<Json, String>` |
| `json::stringify(value: Json)` | `Result<String, String>` with sorted keys and compact separators |
| `json::field(value, key: String)`, `json::at(value, index: Int)` | `Option<Json>`, absent for the wrong container or a missing item |
| `json::as_int`, `json::as_float`, `json::as_string`, `json::as_bool` | An option containing the exact scalar type |

Integer tokens must fit a signed 64-bit value. Decimal and exponent forms become finite 64-bit floats. Duplicate keys, invalid escapes, unpaired surrogates and trailing data produce errors. Both directions limit JSON to 64 nested containers and 1 MiB of UTF-8. Pure JSON operations require no runtime grants.

## Files

Each operation returns a `Result` with a `String` error. Declare the effect in every caller and pass the matching grant when running the application. Missing grants return errors. The generated executable accepts the same flags as `krygo run`.

| Function | Success | Effect | Grant |
| --- | --- | --- | --- |
| `fs::read(path)` | UTF-8 `String` | `FileRead` | `--allow-read DIR` |
| `bytes::read(path)` | Raw `List<Int>`, including non-UTF-8 payloads | `FileRead` | `--allow-read DIR` |
| `bytes::write(path, data)` | `Int` bytes written with the same replacement behavior as `fs::write` | `FileWrite` | `--allow-write DIR` |
| `fs::exists(path)` | `Bool` for a regular file under an existing parent | `FileRead` | `--allow-read DIR` |
| `fs::create(path, data)` | `Int` bytes written to a fresh file | `FileWrite` | `--allow-write DIR` |
| `fs::write(path, data)` | `Int` bytes written, replacing an existing file if present | `FileWrite` | `--allow-write DIR` |

```rust
import std::fs
import std::json

fn save(path: String, score: Int) -> Result<Int, String> uses FileWrite {
    let text = json::stringify(Json::Object({"score": Json::Int(score)}))?
    return fs::write(path, text)
}

fn main() uses Console, FileWrite {
    match save("score.json", 25) {
        Ok(bytes) => { print("Wrote {bytes} bytes") }
        Err(message) => { print(message) }
    }
}
```

The program above needs `krygo run score.kg --allow-write saves` with an existing `saves` directory. Reading and writing can use different directories. A path like `season/one.json` must use forward slashes. Create the parent directories first. The runtime rejects absolute paths, empty components, traversal, links, non-regular files and access to the active trace path. Payloads are limited to 1 MiB. `fs::write` flushes a new file beside its destination before renaming it. `fs::create` uses exclusive creation.

Use dedicated, trusted directories. The runtime performs path checks in a native process. It cannot prevent another process from swapping paths between a check and an operation. Use OS isolation for untrusted programs.

## HTTP

### Routing and bearer authentication

`http::route(req, method, path)` compares the exact request method and path. The query string is separate. `http::bearer(req, expected)` checks the lower-case `authorization` header against a nonempty bearer token. The scheme is case-insensitive and the token is case-sensitive. Pass the token alone, without the scheme. Both helpers are pure and return `Bool`.

The [guard example](../examples/guard.kg) reads `KRYGO_API_TOKEN`, denies access when the value is unavailable and logs only the response status. Its pure tests cover missing credentials, malformed headers and route mismatches. Run `krygo test examples/guard.kg` to test without opening a socket. For a one-request loopback demo with a fictional variable set in the shell, run `krygo run examples/guard.kg --allow-env KRYGO_API_TOKEN --allow-listen 127.0.0.1:8080` and send `GET /private` with the matching bearer header. Protect real credentials with TLS and keep recording disabled. See [server controls](server.md) for the `Clock`-checked `http::cancelled()` and `http::shutdown()` helpers.

### Outbound requests

`http::get(url)` and `http::post(url, body)` require `uses Network` and return `Result<HttpResponse, String>`. A successful transfer exposes `status: Int` and `body: String`, including for 4xx and 5xx responses. POST sends the string as `application/json`. Validate or encode it with `std::json` first. The [HTTP example](../examples/http.kg) reads a URL from the console and prints a title from a JSON response.

To try it offline, put `{"title":"Copa Noturna"}` in `title.json` in an otherwise empty directory. Run `python3 -m http.server 8000 --bind 127.0.0.1` there. From the repository root in a second terminal run

```sh
krygo run examples/http.kg --allow-net http://127.0.0.1:8000 --record title.ktr
```

Enter `http://127.0.0.1:8000/title.json`. The program prints `COPA NOTURNA`. Stop the server, then run `krygo replay examples/http.kg title.ktr`.

- Use `--allow-net-get ORIGIN` or `--allow-net-post ORIGIN` to permit one method. `--allow-net ORIGIN` permits both. Grants are additive and apply to batch workers too. Each option grants one exact origin, including the scheme, host spelling and any explicit port. Omit the path and trailing slash. Repeat the option for additional origins. Only HTTP and HTTPS with ASCII DNS names or IPv4 are supported.
- Live transfers require the system `curl` executable. The runtime disables curl configuration, URL globbing and proxies, leaves certificate verification enabled and does not follow redirects. Connect and total timeouts are 5 and 15 seconds. The URL limit is 8,192 bytes. Each UTF-8 body is limited to 1 MiB.
- [Replay](replay.md) checks the method, URL and POST body and reuses the recorded result without launching curl. Recordings contain cleartext request and response data. Use fictional data and keep traces private.
