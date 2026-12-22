"""Open ephemeral loopback listeners. Replay the same programs after removing data."""
import http.client
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import shutil
import socket
import subprocess
import tempfile
import threading
import time

CLI = Path("target/debug/krygo.exe" if os.name == "nt" else "target/debug/krygo").resolve()
ADDR = "127.0.0.1:0"


def raw(port, message, *, finish_writing=False):
    with socket.create_connection(("127.0.0.1", port), timeout=5) as s:
        if isinstance(message, tuple):
            for part in message:
                s.sendall(part)
                time.sleep(0.01)
            message = b"".join(message)
        else:
            s.sendall(message)
        if finish_writing:
            s.shutdown(socket.SHUT_WR)
        with s.makefile("rb") as stream:
            status = int(stream.readline().split()[1])
            headers = bytearray()
            length = 0
            while True:
                line = stream.readline()
                assert line, "truncated response headers"
                headers.extend(line)
                if line == b"\r\n":
                    break
                if line.lower().startswith(b"content-length:"):
                    length = int(line.split(b":", 1)[1])
            if message.startswith(b"HEAD "):
                length = 0
            body = stream.read(length)
            assert len(body) == length
            # A reset can discard the error reply when the framing limit
            # leaves part of the client's write unread in the socket.
            assert stream.read(1) == b"", ("missing EOF", status)
            return status, bytes(headers) + body


def start(root, file, grants=(), *, record=True, env=None):
    # Compile before launching, so there is no compiler child left by a timeout.
    binary = root / ("app.exe" if os.name == "nt" else "app")
    subprocess.run([CLI, "build", file, "-o", binary], cwd=root, check=True, timeout=90)
    denied = subprocess.run([binary], cwd=root, text=True, capture_output=True, timeout=5)
    assert "Listen denied" in denied.stdout, denied
    tracing = ["--record", "http.ktr"] if record else []
    return subprocess.Popen([binary, "--allow-listen", ADDR, *tracing, *grants],
                            cwd=root, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE)


def port(server):
    first = server.stderr.readline().decode()
    assert first.startswith("krygo: listening on http://127.0.0.1:"), first
    return int(first.rsplit(":", 1)[1])


def replay(root, file, live):
    result = subprocess.run([CLI, "replay", file, "http.ktr"], cwd=root,
                            capture_output=True, check=True, timeout=60)
    assert result.stdout == live and b"replay verified" in result.stderr, result


def protocol(root):
    source = r'''
import std::http
fn route(req: HttpRequest) -> HttpReply {
    if req.path == "/injection" {
        return HttpReply(status: 200, headers: {"X-Bad": "a\r\nb"}, body: "unsafe")
    }
    if req.path == "/bad-type" {
        return HttpReply(status: 200, headers: {"Content-Type": "application/json\r\nX-Bad: bad"}, body: "unsafe")
    }
    if req.path == "/framing" {
        return HttpReply(status: 200, headers: {"cOnTeNt-LeNgTh": "0"}, body: "unsafe")
    }
    if req.path == "/two-types" {
        return HttpReply(status: 200, headers: {"Content-Type": "application/json", "content-type": "text/html"}, body: "unsafe")
    }
    if req.path == "/duplicate" {
        return HttpReply(status: 200, headers: {"Tag": "1", "tag": "2"}, body: "unsafe")
    }
    let tag = req.headers["x-name"].unwrap_or("-")
    return HttpReply(status: 201, headers: {"X-Result": "ok"}, body: "{req.method}|{req.path}|{req.query}|{tag}|{req.body}")
}
fn main() uses Console, Listen {
    match http::serve("127.0.0.1:0", 17, route) {
        Ok(n) => { print(n) }
        Err(msg) => { print(msg) }
    }
}
'''
    file = root / "main.kg"
    file.write_text(source, encoding="utf-8")
    server = start(root, "main.kg")
    try:
        address = port(server)
        line = b"POST /cup?lap=2 HTTP/1.1\r\nHost: test\r\n"
        body = "João".encode()
        status, response = raw(address, line + b"X-Name: M\r\nContent-Length: 5\r\n\r\n" + body)
        assert status == 201 and response.endswith(b"POST|/cup|lap=2|M|" + body), response
        assert b"X-Result: ok" in response
        # Split the frame delimiter and a multibyte code point across writes.
        parts = (line + b"Content-Length: 5\r\n\r", b"\n" + body[:3], body[3:])
        status, split = raw(address, parts)
        assert status == 201 and split.endswith(b"POST|/cup|lap=2|-|" + body), split
        status, head = raw(address, b"HEAD / HTTP/1.1\r\nHost: test\r\n\r\n")
        assert status == 201 and head.endswith(b"\r\n\r\n")
        for data, expected in [
            (b"GET / HTTP/1.1\r\n\r\n", 400),
            (line + b"Content-Length: 0\r\nContent-Length: 2\r\n\r\n", 400),
            (line + b"Content-Length: 1\r\n\r\n\xff", 400),
            (line + b"Transfer-Encoding: chunked\r\n\r\n", 400),
            (line + b"Content-Length: 1048577\r\n\r\n", 413),
            (line + b"Content-Length: 1048577\r\n\r\n" + b"x" * 12288, 413),
            (line + b"X: " + b"x" * 16384 + b"\r\n\r\n", 431),
            (b"GET /bad-type HTTP/1.1\r\nHost: test\r\n\r\n", 500),
            (b"GET /two-types HTTP/1.1\r\nHost: test\r\n\r\n", 500),
            (b"GET /framing HTTP/1.1\r\nHost: test\r\n\r\n", 500),
            (b"GET /duplicate HTTP/1.1\r\nHost: test\r\n\r\n", 500),
            (b"GET /injection HTTP/1.1\r\nHost: test\r\n\r\n", 500),
        ]:
            assert raw(address, data)[0] == expected, expected
        # Reusing a frame after an invalid reply or an oversized allocation
        # must not leak any previous headers or payload to a later client.
        large = b"secret" * 4096
        status, big = raw(address, line + b"Content-Length: 24576\r\n\r\n" + large)
        assert status == 201 and big.endswith(large)
        status, small = raw(address, b"GET /ok HTTP/1.1\r\nHost: test\r\n\r\n")
        assert status == 201 and small.split(b"\r\n\r\n")[1] == b"GET|/ok||-|", small
        assert b"secret" not in small and b"unsafe" not in small
        out, err = server.communicate(timeout=5)
        assert server.returncode == 0 and out.strip() == b"17", (out, err)
    finally:
        if server.poll() is None:
            server.kill()
            server.wait()
    replay(root, "main.kg", out)
    file.write_text(source.replace("X-Result", "X-Changed"), encoding="utf-8")
    mismatch = subprocess.run([CLI, "replay", "main.kg", "http.ktr"], cwd=root,
                              capture_output=True, timeout=60)
    assert mismatch.returncode and b"server.reply arguments changed" in mismatch.stderr, mismatch
    print("HTTP: bounded framing, headers, Unicode, HEAD, invalid requests, injection, replay")


def live_frames(root):
    # No recording. A bodyless first read may bypass the raw frame buffer.
    # Alternate with partial headers, a pending body and invalid framing.
    (root / "main.kg").write_text(r"""
import std::http
fn route(req: HttpRequest) -> HttpReply {
    let host = req.headers["host"].unwrap_or("-")
    return http::text(200, "{req.method}|{req.path}|{req.query}|{host}|{req.body}")
}
fn main() uses Listen, Console {
    match http::serve("127.0.0.1:0", 16, route) {
        Ok(n) => { print(n) }
        Err(msg) => { print(msg) }
    }
}
""", encoding="utf-8")
    server = start(root, "main.kg", record=False,
                   env=dict(os.environ, KRYGO_HTTP_TIMEOUT_MS="1000"))
    try:
        address = port(server)
        get = b"GET /ok?x HTTP/1.1\r\nHoST: first\r\n"
        post = b"POST /data HTTP/1.1\r\nhost: second\r\ncOnTeNt-LeNgTh: 3\r\n\r\n"
        # The listener may sit idle longer than the configured I/O budget.
        # Each accepted socket still gets its own full request deadline.
        time.sleep(1.2)
        assert raw(address, (b"", get + b"\r\n"))[0] == 200
        # Wait for the server without completing the request. Both an empty
        # socket and a missing body must time out, close and free the listener.
        for prefix in (b"", post + b"a"):
            with socket.create_connection(("127.0.0.1", address), timeout=5) as stalled:
                if prefix:
                    stalled.sendall(prefix)
                with stalled.makefile("rb") as stream:
                    error = stream.read()
                assert error.startswith(b"HTTP/1.1 408 "), error
        # Exercise a final write larger than the socket's usual send buffer.
        # raw() checks both the complete response and the subsequent EOF.
        large = b"0123456789abcdef" * 16384
        echo = b"POST /echo HTTP/1.1\r\nHost: test\r\nContent-Length: %d\r\n\r\n" % len(large)
        for parts, status, body in [
            (get + b"\r\n", 200, b"GET|/ok|x|first|"),
            ((post, b"a\xc3", b"\xa9"), 200, b"POST|/data||second|a\xc3\xa9"),
            # Send nothing initially. A would-block is not itself a timeout.
            ((b"", get, b"\r\n"), 200, b"GET|/ok|x|first|"),
            (get + b"Host: second\r\n\r\n", 400, None),
            (get + b"ExPeCt: 100-continue\r\n\r\n", 417, None),
            (get + b"transfer-encoding: chunked\r\n\r\n", 400, None),
            ((get + b"\r", b"\n"), 200, b"GET|/ok|x|first|"),
            (get + b"X: " + b"z" * 5000 + b"\r\n\r\n", 200, b"GET|/ok|x|first|"),
            (post + b"abc", 200, b"POST|/data||second|abc"),
            (echo + large, 200, b"POST|/echo||test|" + large),
            (b"GET / HTTP/1.1\r\nHost: \t\r\n\r\n", 400, None),
            (get + b"Content-Length: 0\r\n\r\n", 200, b"GET|/ok|x|first|"),
        ]:
            actual, reply = raw(address, parts)
            assert actual == status, (actual, reply)
            if body is not None:
                assert reply.split(b"\r\n\r\n", 1)[1] == body, reply
        # A client may finish its writes while the response is still pending.
        # Check the last byte and EOF in both directions of close initiation.
        status, reply = raw(address, echo + large, finish_writing=True)
        assert status == 200 and reply.split(b"\r\n\r\n", 1)[1] == b"POST|/echo||test|" + large
        out, err = server.communicate(timeout=5)
        assert server.returncode == 0 and out.strip() == b"16", (out, err)
    finally:
        if server.poll() is None:
            server.kill()
            server.wait()
    print("HTTP: live frames, mixed-case headers, fragmented reads and empty bodies")


def handler_effects(root):
    # A no-Clock callback needs no cancellation timer, even when main itself
    # uses Clock or other listeners use cancellation and cooperative drain.
    # Exercise successive listeners plus replay in a single runtime.
    (root / "main.kg").write_text(r"""
import std::http
fn plain(req: HttpRequest) -> HttpReply {
    return http::text(200, req.path)
}
fn stop() -> Bool uses Clock {
    assert(!http::cancelled())
    return http::shutdown()
}
fn controlled(req: HttpRequest) -> HttpReply uses Clock {
    assert(stop())
    assert(http::cancelled())
    return http::text(200, req.path)
}
fn main() uses Listen, Console, Clock {
    assert(!http::cancelled())
    assert(!http::shutdown())
    match http::serve("127.0.0.1:0", 1, plain) {
        Ok(n) => { print(n) }
        Err(msg) => { print(msg) }
    }
    match http::serve("127.0.0.1:0", 0, controlled) {
        Ok(n) => { print(n) }
        Err(msg) => { print(msg) }
    }
    assert(!http::cancelled())
    assert(!http::shutdown())
    match http::serve("127.0.0.1:0", 1, plain) {
        Ok(n) => { print(n) }
        Err(msg) => { print(msg) }
    }
}
""", encoding="utf-8")
    for record in [False, True]:
        server = start(root, "main.kg", record=record)
        try:
            for path in [b"/first", b"/stop", b"/last"]:
                status, reply = raw(port(server), b"GET " + path + b" HTTP/1.1\r\nHost: test\r\n\r\n")
                assert status == 200 and reply.endswith(path), reply
            out, err = server.communicate(timeout=5)
            assert server.returncode == 0 and out.splitlines() == [b"1", b"1", b"1"], (out, err)
        finally:
            if server.poll() is None:
                server.kill()
                server.wait()
        if record:
            replay(root, "main.kg", out)
        (root / ("app.exe" if os.name == "nt" else "app")).unlink()
    print("HTTP: clock-free handler, transitive cancellation and drain, subsequent listeners and replay")


def windows_deadlines(root):
    probe = Path("tests/http/windows_deadlines.rs").resolve()
    subprocess.run(["rustc", "--edition=2021", probe, "-o", "check.exe"],
                   cwd=root, check=True, timeout=90)
    subprocess.run([root / "check.exe"], cwd=root, check=True, timeout=15,
                   env=dict(os.environ, KRYGO_HTTP_TIMEOUT_MS="10000"))


def concurrent_requests(root):
    # Exercise the ordinary one-response path under both Vértice burst sizes.
    # Clients omit, change and repeat headers while sharing the same listener.
    (root / "main.kg").write_text('''import std::http
fn route(req: HttpRequest) -> HttpReply {
    let tag = req.headers["x-id"].unwrap_or("-")
    return http::text(200, "{req.method}|{req.path}|{tag}")
}
fn main() uses Listen, Console {
    match http::serve("127.0.0.1:0", 47, route) {
        Ok(n) => { print(n) }
        Err(msg) => { print(msg) }
    }
}
''', encoding="utf-8")
    server = start(root, "main.kg")
    try:
        address = port(server)

        def request(i):
            tag = str(i).encode() if i % 2 else b"-"
            headers = b"x-ID: " + tag + b"\r\n" if i % 2 else b""
            if i == 0:
                headers += b"".join(b"X-%d: abc\r\n" % n for n in range(20))
            if i == 1:
                headers += b"X-Large: " + b"a" * 1024 + b"\r\n"
            if i == 3:
                headers += b"X-id: duplicate\r\n"
            method = b"GET" if i % 3 else b"OPTIONS"
            path = b"/" + b"z" * 600 if i == 2 else b"/health"
            gate.wait()
            status, reply = raw(address, method + b" " + path + b" HTTP/1.1\r\nHost: test\r\n"
                                b"Connection: keep-alive\r\n" + headers + b"\r\n")
            assert b"Connection: close\r\n" in reply, reply
            if i == 3:
                assert status == 400
            else:
                expected = b"|".join((method, path, tag))
                assert status == 200 and reply.split(b"\r\n\r\n")[1] == expected, reply

        # An empty value differs from a missing header. A new key must
        # not hide an omitted one just because the map has the same size.
        for headers, expected in [
            (b"X-ID: previous\r\n", b"previous"),
            (b"x-id:\t \r\n", b""),
            (b"X-New: different\r\n", b"-"),
            (b"x-Id: updated\r\n", b"updated"),
            (b"X-ID:\r\nx-id: duplicate\r\n", None),
            (b"x-id: \x00\r\n", None),
            (b"", b"-"),
        ]:
            status, reply = raw(address, b"GET /check HTTP/1.1\r\nHost: test\r\n" + headers + b"\r\n")
            if expected is None:
                assert status == 400, reply
            else:
                assert status == 200 and reply.endswith(b"GET|/check|" + expected), reply

        for clients in (8, 32):
            gate = threading.Barrier(clients, timeout=15)
            with ThreadPoolExecutor(clients) as pool:
                list(pool.map(request, range(clients)))
        out, err = server.communicate(timeout=10)
        assert server.returncode == 0 and out.strip() == b"47", (out, err)
    finally:
        if server.poll() is None:
            server.kill()
            server.wait()
    replay(root, "main.kg", out)
    print("HTTP: isolated headers and connection close at 8 and 32 clients, offline replay")


def reply_headers(root):
    (root / "main.kg").write_text('''import std::http
fn route(req: HttpRequest) -> HttpReply {
    if req.path == "/echo" {
        let saved = http::text(200, req.body)
        let copy = http::text(200, req.query)
        assert_eq(saved.body, req.body)
        assert_eq(copy.body, req.query)
        return saved
    }
    if req.path == "/custom" {
        return HttpReply(status: 200, headers: {"Content-Type": "custom/type"}, body: "custom")
    }
    if req.path == "/extra" {
        return HttpReply(status: 200, headers: {"Content-Type": "custom/type", "X-Private": "one"}, body: "extra")
    }
    if req.path == "/html" { return http::html(200, "html") }
    if req.path == "/json" { return http::json(200, "true") }
    let first = http::text(200, "text")
    let second = http::json(200, "null")
    assert(first.headers != second.headers)
    return first
}
fn main() uses Listen, Console {
    match http::serve("127.0.0.1:0", 13, route) {
        Ok(n) => { print(n) }
        Err(msg) => { print(msg) }
    }
}
''', encoding="utf-8")
    server = start(root, "main.kg")
    try:
        address = port(server)
        for path, kind in [("custom", "custom/type"), ("text", "text/plain; charset=utf-8"),
                           ("json", "application/json"), ("html", "text/html; charset=utf-8"),
                           ("extra", "custom/type"), ("json", "application/json"),
                           ("text", "text/plain; charset=utf-8"), ("json", "application/json")]:
            status, response = raw(address, f"GET /{path} HTTP/1.1\r\nHost: test\r\n\r\n".encode())
            headers, body = response.split(b"\r\n\r\n")
            assert status == 200 and body == (b"true" if path == "json" else path.encode())
            assert headers.count(b"Content-Type: ") == 1
            assert ("Content-Type: " + kind).encode() in headers.split(b"\r\n")
            assert (b"X-Private: one" in headers) == (path == "extra")
        for payload in ("café 🏁".encode(), b"", b"z"*4097, b"x", b"end"):
            msg = (b"POST /echo?private HTTP/1.1\r\nHost: test\r\nContent-Length: "
                   + str(len(payload)).encode() + b"\r\n\r\n" + payload)
            status, response = raw(address, msg)
            assert status == 200 and response.split(b"\r\n\r\n", 1)[1] == payload
        out, err = server.communicate(timeout=10)
        assert server.returncode == 0 and out.strip() == b"13", (out, err)
    finally:
        if server.poll() is None:
            server.kill()
            server.wait()
    replay(root, "main.kg", out)
    print("HTTP: standard reply ownership, content-type changes and custom header isolation")


def vertice(root):
    shutil.copytree("examples/vertice", root / "game")
    file = root / "game/api.kg"
    source = file.read_text(encoding="utf-8").replace(':8080", 0,', ':0", 7,')
    file.write_text(source, encoding="utf-8")
    (root / "data").mkdir()
    server = start(root, "game/api.kg", ["--allow-read", "data", "--allow-write", "data"])
    try:
        address = port(server)

        def send(path, command=None):
            connection = http.client.HTTPConnection("127.0.0.1", address, timeout=5)
            payload = json.dumps({"command": command}) if command else None
            connection.request("POST" if command else "GET", path, payload,
                               {"Content-Type": "application/json"})
            response = connection.getresponse()
            data = response.read()
            connection.close()
            return response.status, data

        assert send("/health")[0] == 200
        for line in (root / "game/season.txt").read_text(encoding="utf-8").splitlines()[:4]:
            assert send("/commands", line)[0] == 200
        assert send("/commands", line)[0] == 409
        profile = json.loads(send("/profile")[1])
        assert profile["credits"] == 13350 and len(profile["journal"]) == 4
        out, err = server.communicate(timeout=5)
        assert server.returncode == 0, err
    finally:
        if server.poll() is None:
            server.kill()
            server.wait()
    shutil.rmtree(root / "data")
    replay(root, "game/api.kg", out)
    assert not (root / "data").exists()
    print("Vértice API: full season, duplicate settlement rejected, offline replay")


if __name__ == "__main__":
    if os.name == "nt":
        with tempfile.TemporaryDirectory() as temp:
            windows_deadlines(Path(temp))
    for case in [protocol, live_frames, handler_effects, concurrent_requests, reply_headers, vertice]:
        with tempfile.TemporaryDirectory() as temp:
            case(Path(temp))
