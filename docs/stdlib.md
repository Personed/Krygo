# Standard library

Use `import std::text` and call `text::upper("Krygo")`. A module can have a local alias, as in `import std::fs as files`. Each source file declares its own imports. The compiler checks arity, types and transitive effects before generating native code.

## Parallel work and HTTP services

- [`std::task`](concurrency.md) provides `spawn`, `cancel`, `cancelled`, `join`, ordered parallel `map` and the effect-aware `batch` and `try_map` operations. `Task<T>` values represent computations that return `T`.
- [`std::http` as a server](server.md) provides `serve`, `serve_keep_alive` and `serve_stream` plus `text`, `html` and `json` response builders. Inbound sockets require `Listen` and `--allow-listen IP:PORT`. See [the client section](#http) for outbound requests.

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

`http::get(url)` and `http::post(url, body)` require `uses Network` and return `Result<HttpResponse, String>`. A successful transfer exposes `status: Int` and `body: String`, including for 4xx and 5xx responses. POST sends the string as `application/json`. Validate or encode it with `std::json` first. The [HTTP example](../examples/http.kg) reads a URL from the console and prints a title from a JSON response.

To try it offline, put `{"title":"Copa Noturna"}` in `title.json` in an otherwise empty directory. Run `python3 -m http.server 8000 --bind 127.0.0.1` there. From the repository root in a second terminal run

```sh
krygo run examples/http.kg --allow-net http://127.0.0.1:8000 --record title.ktr
```

Enter `http://127.0.0.1:8000/title.json`. The program prints `COPA NOTURNA`. Stop the server, then run `krygo replay examples/http.kg title.ktr`.

- Each `--allow-net` grants one exact origin, including the scheme, host spelling and any explicit port. Omit the path and trailing slash. Repeat the option for additional origins. Only HTTP and HTTPS with ASCII DNS names or IPv4 are supported.
- Live transfers require the system `curl` executable. The runtime disables curl configuration, URL globbing and proxies, leaves certificate verification enabled and does not follow redirects. Connect and total timeouts are 5 and 15 seconds. The URL limit is 8,192 bytes. Each UTF-8 body is limited to 1 MiB.
- [Replay](replay.md) checks the method, URL and POST body and reuses the recorded result without launching curl. Recordings contain cleartext request and response data. Use fictional data and keep traces private.
