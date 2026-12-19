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

The [standalone server](../examples/server.kg) uses a count of zero and keeps listening until interrupted. Use a positive count for a complete trace. An interrupted recording has no end marker.

## Handler contract

`http::serve(address, count, handler)` returns `Result<Int, String>`. Each accepted connection counts once, including a malformed request. The count must be nonnegative. The address must be a numeric IP and port. Port zero selects a free port. The runtime reports the bound address on stderr. Repeat `--allow-listen` for additional allowed addresses. Arguments supplied to a built application work the same way.

A handler is a named, non-generic function receiving one `HttpRequest`. Its effects propagate to the caller. A handler may read or write files if the caller supplies the matching grants. It cannot start another listener. The server invokes one handler at a time in acceptance order. This keeps a profile update and its effects together. A handler can run [task batches](concurrency.md) within its declared effects.

| Field | Type | Meaning |
| --- | --- | --- |
| `method` | `String` | Request method, for example `GET` |
| `path` | `String` | Path before the first question mark, without percent decoding |
| `query` | `String` | Raw query without the question mark, empty when absent |
| `headers` | `Map<String, String>` | Lowercase header names and trimmed values |
| `body` | `String` | UTF-8 body, up to 1 MiB |

Return `http::text(status, body)`, `http::html(status, body)` or `http::json(status, encodedBody)`. All three produce an `HttpReply`. Encode dynamic JSON with `json::stringify` first. Construct `HttpReply(status: 201, headers: {"X-Result": "created"}, body: data)` for custom headers. A plain `HttpResponse` also works and defaults to UTF-8 text.

The server writes the content length and closes each connection. HEAD suppresses the body. Replies with an invalid status, invalid or reserved transport headers, or oversized output become HTTP 500. The runtime rejects duplicate request headers, transfer encoding, missing HTTP/1.1 Host, malformed lengths and invalid text. Request headers are limited to 16 KiB and input has a 10-second deadline. Both body directions have a 1 MiB limit.

## HTTPS

Use the same Krygo source for HTTP and HTTPS. Build once and supply the PEM certificate chain and matching unencrypted private key whenever you start the HTTPS executable.

```sh
krygo build examples/server.kg --tls -o secure-server
./secure-server --allow-listen 127.0.0.1:8080 --tls-cert chain.pem --tls-key private.pem
```

For a single run, use `krygo run examples/server.kg --allow-listen 127.0.0.1:8080 --tls-cert chain.pem --tls-key private.pem`. Test against a hostname in the certificate, for example `curl --cacert ca.pem https://localhost:8080/health` with your local CA. Keep the private key outside project data directories, source control and read grants.

The optional build uses Rust 1.85+, Cargo, a C toolchain and the [pinned dependency graph](../support/tls/Cargo.lock). The first build requires access to the crate registry unless the dependencies are cached. The executable uses rustls with TLS 1.3 and advertises HTTP/1.1. It fails at startup without a valid key pair. A failed handshake counts as a rejected connection and cannot reach a handler in plaintext. The handshake shares the request deadline. Pass new credentials on restart to rotate them.

## Deployment scope

This is a small HTTP/1.0 and HTTP/1.1 development server. It lacks client authentication, streaming, chunked transfer, WebSockets and persistent connections. Keep examples on loopback. For public deployments use a front end that handles access control and traffic limits. Treat traces as private because they contain request headers and bodies.

Try the [Vértice API](../examples/vertice/README.md) to see a real profile updated from a JSON command.
