# Native HTTP server

`std::http` includes a server implemented with native TCP sockets. It needs an explicit `Listen` effect and an exact bind grant. The HTTP client continues to use `Network` and `--allow-net` independently.

```rust
import std::http

fn route(req: HttpRequest) -> HttpReply {
    if req.method == "GET" && req.path == "/health" {
        return http::json(200, "{{\"ok\":true}}")
    }
    return http::text(404, "Not found")
}

fn main() uses Console, Listen {
    match http::serve("127.0.0.1:8080", 2, route) {
        Ok(n) => { print("Served {n} requests") }
        Err(message) => { print(message) }
    }
}
```

Save this as `app.kg` and start the server.

```sh
krygo run app.kg --allow-listen 127.0.0.1:8080 --record web.ktr
```

From a second terminal, send two requests and let the server exit.

```sh
curl -i http://127.0.0.1:8080/health
curl -i http://127.0.0.1:8080/missing
krygo replay app.kg web.ktr
```

The [standalone server](../examples/server.kg) uses a count of zero and keeps listening until interrupted. Use a positive count or call `http::shutdown()` in a handler for a complete trace. An interrupted recording has no end marker.

## Handler contract

`http::serve(address, count, handler)` returns `Result<Int, String>`. Each processed request counts once, including a malformed request. The count must be nonnegative. The address must be a numeric IP and port. Port zero selects a free port. The runtime reports the bound address on stderr. Repeat `--allow-listen` for additional allowed addresses. Arguments supplied to a built application work the same way.

A handler is a named, non-generic function receiving one `HttpRequest`. Its effects propagate to the caller. A handler may read or write files if the caller supplies the matching grants. It cannot start another listener. The original modes invoke one handler at a time. Use [parallel handlers](#parallel-handlers) for pure work on independent connections. The default order is the order in which connections are accepted. The optional pool dispatches complete frames as they become ready. This keeps a profile update and its effects together. A handler can run [task batches](concurrency.md) within its declared effects.

| Field | Type | Meaning |
| --- | --- | --- |
| `method` | `String` | Request method, for example `GET` |
| `path` | `String` | Path before the first question mark, without percent decoding |
| `query` | `String` | Raw query without the question mark, empty when absent |
| `headers` | `Map<String, String>` | Lowercase header names and trimmed values |
| `body` | `String` | UTF-8 body, up to 1 MiB |

Return `http::text(status, body)`, `http::html(status, body)` or `http::json(status, encodedBody)`. All three produce an `HttpReply`. Encode dynamic JSON with `json::stringify` first. Construct `HttpReply(status: 201, headers: {"X-Result": "created"}, body: data)` for custom headers. A plain `HttpResponse` also works and defaults to UTF-8 text.

The original `http::serve` mode writes the content length and closes each connection. HEAD suppresses the body. Replies with an invalid status, invalid or reserved transport headers, or oversized output become HTTP 500. The runtime rejects duplicate request headers, transfer encoding, missing HTTP/1.1 Host, malformed lengths and invalid text. Request headers are limited to 16 KiB and input has a 10-second deadline. Both body directions have a 1 MiB limit.

## Persistent connections and streaming

`http::serve_keep_alive(address, count, handler)` uses the same handler as `serve`. For HTTP/1.1 it processes pipelined requests in order, until a client requests close, a request fails or the server reaches its count. A positive count covers requests, including rejected frames. Idle disconnects between requests do not consume the budget. By default, one connection occupies the server while it waits for the next request. The optional pool parks idle connections. Set `KRYGO_HTTP_TIMEOUT_MS` to an integer from 1 to 300000 to adjust the default 10000 ms socket deadline. This does not interrupt application code.

`http::serve_stream(address, count, generator)` sends HTTP 200 UTF-8 text in chunks. Its named generator accepts `(HttpRequest, Int)` and returns `String`. The first index is zero. Return an empty string to finish. HEAD skips the generator. Responses allow 4096 nonempty chunks and 1 MiB total. A failure after sending the headers can truncate the response. See the [two-request example](../examples/stream.kg).

Both modes accept HTTP/1.1 chunked bodies with up to 1 MiB of decoded text and 16 KiB of framing. They reject conflicting lengths, trailers and chunk extensions. UTF-8 characters may span chunks. The recording stores a canonical request and checks each outgoing chunk during replay. Use a bounded count or a graceful shutdown when recording.

## Parallel handlers

`http::serve_parallel(address, count, handler)` serves persistent HTTP/1.1 connections with a bounded pool. In the opening example, change `http::serve` to `http::serve_parallel` and start the listener without `--record` to try it. The calling function still needs `Listen` and an exact bind grant.

The handler must be a named, non-generic, pure function from `HttpRequest` to `HttpReply` or `HttpResponse`. The compiler rejects effectful handlers with `E091`. This includes handlers calling the `Clock`-checked cancellation and shutdown APIs. Use a positive request budget for an automatic stop.

Socket workers can run handlers for separate connections at the same time. Each worker has private scratch buffers and no runtime grants. Requests on one connection stay ordered, including pipelined requests. Workers finish their current replies before the listener returns. Use this mode for CPU-intensive handlers. For short replies, sending work to another thread can cost more than executing the handler directly.

## Concurrent connections

Set `KRYGO_HTTP_WORKERS` when starting any of the four serving modes. Existing programs keep their original serial behavior when the pool options are unset.

```sh
KRYGO_HTTP_WORKERS=4 KRYGO_HTTP_QUEUE=64 KRYGO_HTTP_IDLE_TIMEOUT_MS=5000 \
  krygo run app.kg --allow-listen 127.0.0.1:8080
```

The first four settings below each enable the pool. The others also apply to serial serving. Durations are integer milliseconds.

| Setting | Range | Default | What it controls |
| --- | --- | --- | --- |
| `KRYGO_HTTP_WORKERS` | 1–32 | 1, or available CPUs clamped to 2–32 for `serve_parallel` | Maximum concurrent socket workers |
| `KRYGO_HTTP_QUEUE` | 1–1024 | 64 | Total waiting and parked connections |
| `KRYGO_HTTP_IDLE_TIMEOUT_MS` | 1–300000 | 10000 | Time between persistent requests |
| `KRYGO_HTTP_QUEUE_TIMEOUT_MS` | 1–300000 | off | Maximum age of a queued request when selected for dispatch |
| `KRYGO_HTTP_TIMEOUT_MS` | 1–300000 | 10000 | Request I/O including TLS negotiation, and a separate write budget |
| `KRYGO_HTTP_HANDLER_TIMEOUT_MS` | 1–300000 | 10000 | Cooperative deadline starting at handler dispatch |
| `KRYGO_HTTP_METRICS` | 0 or 1 | 0 | Write live listener metrics to stderr |

Each idle keep-alive connection releases its worker. An incomplete request can occupy a worker until its I/O deadline. The server admits connections in small batches so ready requests get a turn during bursts. The queue limit includes waiting and parked sockets together. With four workers and `KRYGO_HTTP_QUEUE=1`, the server can hold four active connections plus one waiting or parked connection. It can close a parked connection to free the slot. At capacity, new clients wait in the operating system backlog. Per-connection pipelining stays ordered. Across connections a complete request may run before an earlier, fragmented request.

With a queue timeout, the server checks the age of each accepted socket as it leaves the waiting queue. An expired request receives HTTP 503 and counts toward the limit. Its handler never runs. Time in the OS backlog and idle intervals between requests are excluded. For a returning peer the timer starts when the pool detects the next request. A saturated server can take longer than this interval to send the error.

On Linux and macOS, the pool starts socket workers on demand. On Windows, it starts them before announcing the listener to avoid thread creation during the first burst. All platforms reuse workers until shutdown. With a serial handler, a complete plaintext keep-alive request can run entirely on the dispatcher. A partial header, a stalled connection, TLS or a pending final write still goes to a worker.

On Windows, the plaintext keep-alive pool limits speculative accepts to one batch of workers. A socket that has received no bytes can rejoin the bounded queue for up to 2 ms after acceptance. It keeps its original read deadline. A lone plaintext client that just received a reply gets up to 100 µs on Windows or 35 µs on Linux and macOS to send its next request before the server checks the backlog. This can cost extra polling during a burst. See the [Windows measurements](../benchmarks/results/v1.3.0/http.md).

Recording runs every handler serially, including those passed to `serve_parallel`. It waits for each write outcome and captures the actual dispatch order. Replay runs offline without a listener or socket workers and ignores the live pool settings.

## Listener metrics

Set `KRYGO_HTTP_METRICS=1` for a live run. Every 1,024 completions and once more when the serve call finishes, stderr receives a line beginning with `krygo http: ` followed by a JSON object. Each listener starts new counters. Recording and replay omit these reports. Metrics contain no paths, headers, bodies or peer addresses.

| Field | Meaning |
| --- | --- |
| `final` | True for the last report after all workers finish. |
| `requests`, `requests_per_second` | Completed dispatches and average rate since listener setup, including idle time. |
| `p95_us` | Nearest-rank 95th percentile in microseconds over the most recent 1,024 completions or fewer. Timing begins after framing and ends at the response write or handoff to a writer. Use a client benchmark to include network and queue delays. |
| `rejected`, `reused` | Framing failures and expired requests, and requests on an existing connection. Application error responses do not increment `rejected`. |
| `parallel`, `active_peak` | Valid dispatches to parallel handlers and maximum simultaneous dispatches across all handlers. |
| `worker_jobs`, `workers_peak` | Jobs submitted to socket workers and peak occupied worker slots. A single request can involve multiple jobs. |
| `queue_peak` | Highest observed count of waiting plus parked connections. |

## Routes, cancellation and shutdown

`http::route(req, method, path)` matches the exact method and path without the query. `http::bearer(req, token)` checks a bearer credential in the lowercase `authorization` header. See the [guarded route](../examples/guard.kg) for a server that gets its expected token from a granted environment variable. Use TLS for credentials. Recordings contain headers, request bodies and the results of environment reads. Use test tokens when recording.

The two control functions require `Clock` in the handler and its caller.

- Check `http::cancelled()` between units of work. It returns true after the handler deadline or a shutdown request. Polls are recorded as `server.cancelled` events and replayed with the original answers. A deadline does not interrupt application code, undo effects or choose a response for the handler.
- Call `http::shutdown()` from an authorized route. The first call in the active handler returns true. Repeated calls and calls outside the handler return false. Finish the response normally. A stream generator should return an empty string when done.

```rust
fn guarded(req: HttpRequest, token: String) -> HttpReply uses Clock {
    if !http::route(req, "POST", "/stop") {
        return http::text(404, "Not found")
    }
    if !http::bearer(req, token) {
        return http::text(401, "Unauthorized")
    }
    if http::shutdown() {
        return http::text(200, "Stopping")
    }
    return http::text(409, "Already stopping")
}
```

Shutdown finishes the current response and drains final writes already in progress, subject to their socket deadlines. No further handler starts. Idle connections, queued requests and incomplete reads close without counting toward the returned total. The serve call then returns even for a count of zero. State resets for the next listener.

## HTTPS

Use the same Krygo source for HTTP and HTTPS. Build once and supply the PEM certificate chain and matching unencrypted private key whenever you start the HTTPS executable.

```sh
krygo build examples/server.kg --tls -o secure-server
./secure-server --allow-listen 127.0.0.1:8080 --tls-cert chain.pem --tls-key private.pem
```

For a single run, use `krygo run examples/server.kg --allow-listen 127.0.0.1:8080 --tls-cert chain.pem --tls-key private.pem`. Test against a hostname in the certificate, for example `curl --cacert ca.pem https://localhost:8080/health` with your local CA. Keep the private key outside project data directories, source control and read grants.

The optional build uses Rust 1.85+, Cargo, a C toolchain and the [pinned dependency graph](../support/tls/Cargo.lock). The first build requires access to the crate registry unless the dependencies are cached. The executable uses rustls with TLS 1.3 and advertises HTTP/1.1. It fails at startup without a valid key pair. A failed handshake counts as a rejected connection and cannot reach a handler in plaintext. The handshake shares the request deadline. Pass new credentials on restart to rotate them.

## Deployment scope

This is a small HTTP/1.0 and HTTP/1.1 development server. Client certificates and WebSockets are unsupported. Keep examples on loopback. For public deployments use a front end that handles access control and traffic limits. Treat traces as private because they contain request headers and bodies.

Try the [Vértice API](../examples/vertice/README.md) to see a real profile updated from a JSON command.
