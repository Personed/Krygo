"""Exercise HTTP concurrency and replay on real loopback sockets."""
from concurrent.futures import ThreadPoolExecutor
from contextlib import closing, contextmanager, ExitStack
from http.client import HTTPConnection
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import threading
import time

from server import ADDR, CLI, port


APP = '''import std::http
fn reply(req: HttpRequest) -> HttpReply uses Console, Clock {
    if http::route(req, "POST", "/drain") {
        if !http::bearer(req, "test-key") {
            return http::text(401, "denied")
        }
        assert(http::shutdown())
        assert(!http::shutdown())
        assert(http::cancelled())
        return http::text(200, "offline")
    }
    if req.path == "/wait" {
        print("waiting")
        assert_eq(input(), "resume")
        if http::cancelled() {
            return http::text(503, "expired")
        }
    }
    return http::text(200, "{req.path}|{req.body}")
}
fn main() uses Listen, Console, Clock {
    assert(!http::shutdown())
    match http::serve_keep_alive("127.0.0.1:0", 0, reply) {
        Ok(n) => { print(n) }
        Err(msg) => { print(msg) }
    }
    assert(!http::shutdown())
}
'''

STREAM = '''import std::http
fn chunk(req: HttpRequest, i: Int) -> String {
    if i == 0 { return req.path }
    if i == 1 { return req.body }
    return ""
}
fn main() uses Listen, Console {
    print(http::serve_stream("127.0.0.1:0", 8, chunk).unwrap_or(-1))
}
'''


def build(root, source):
    app = root / ("app.exe" if os.name == "nt" else "app")
    (root / "main.kg").write_text(source, encoding="utf-8")
    subprocess.run([CLI, "build", "main.kg", "-o", app], cwd=root, check=True, timeout=90)
    return app


@contextmanager
def serve(app, *, workers=2, queue=8, idle=10000, record=False):
    env = dict(os.environ, KRYGO_HTTP_TIMEOUT_MS="15000", KRYGO_HTTP_WORKERS=str(workers),
               KRYGO_HTTP_QUEUE=str(queue), KRYGO_HTTP_IDLE_TIMEOUT_MS=str(idle),
               KRYGO_HTTP_HANDLER_TIMEOUT_MS="50")
    args = ["--record", "http.ktr"] if record else []
    server = subprocess.Popen([app, "--allow-listen", ADDR, *args], cwd=app.parent, env=env,
                              stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    try:
        yield server, port(server)
    finally:
        if server.poll() is None:
            server.kill()
            server.communicate(timeout=5)


def check_replay(app, expected):
    subprocess.run([CLI, "trace", "verify", "http.ktr"], cwd=app.parent, check=True, timeout=10)
    # No listener, pool, clock budget or live input on replay.
    replay = subprocess.run([app, "--replay", "http.ktr"], cwd=app.parent,
                            env=dict(os.environ, KRYGO_HTTP_WORKERS="invalid"),
                            stdin=subprocess.DEVNULL, capture_output=True, check=True, timeout=5)
    assert replay.stdout.splitlines() == expected and b"replay verified" in replay.stderr, replay


def client(address):
    return HTTPConnection("127.0.0.1", address, timeout=4)


def request(peer, path, *, token=None, body=None, expected=200):
    headers = {"Authorization": "Bearer " + token} if token else {}
    method = "POST" if token or body else "GET"
    peer.request(method, path, body=body, headers=headers)
    reply = peer.getresponse()
    data = reply.read()
    assert reply.status == expected, (reply.status, data)
    return data


def drain(peer, server, count):
    assert request(peer, "/drain?now", token="test-key") == b"offline"
    assert peer.sock is None, "shutdown must close the connection"
    out, err = server.communicate(timeout=5)
    assert server.returncode == 0 and out.strip() == str(count).encode(), (out, err)


def worker_lifetime(app):
    # Linux exposes actual thread IDs, so no latency threshold is needed.
    if not Path("/proc/self/task").is_dir():
        return
    with serve(app, workers=4) as (server, address):
        tasks = Path(f"/proc/{server.pid}/task")

        def workers():
            return {p.name for p in tasks.iterdir() if p.name != str(server.pid)}

        assert not workers(), "an idle listener started socket workers"
        endpoint = ("127.0.0.1", address)
        head = b"POST /body HTTP/1.1\r\nHost: test\r\nContent-Length: 1\r\nConnection: close\r\n\r\n"
        previous = None
        for _ in range(2):
            with (socket.create_connection(endpoint, timeout=4) as a,
                  socket.create_connection(endpoint, timeout=4) as b):
                for peer in (a, b):
                    peer.sendall(head)
                deadline = time.monotonic() + 3
                while len(workers()) < 2 and time.monotonic() < deadline:
                    time.sleep(0.01)
                active = workers()
                assert len(active) == 2, active
                assert previous is None or previous == active, "workers were not reused"
                previous = active
                for peer in (a, b):
                    peer.sendall(b"X")
                    with peer.makefile("rb") as stream:
                        assert stream.read().endswith(b"/body|X")
                assert workers() == active, "workers changed during the batch"
        with closing(client(address)) as last:
            drain(last, server, 5)


def persistent(app, record):
    with serve(app, record=record) as (server, address):
        with socket.create_connection(("127.0.0.1", address), timeout=4) as partial:
            # A blocked reader and three idle peers leave one worker for the
            # next complete frame. Do not release the reader until shutdown.
            partial.sendall(b"GET /incomplete HTTP/1.1\r\nHost:")
            with closing(client(address)) as a, closing(client(address)) as b, closing(client(address)) as c:
                for peer, path in [(a, "/a"), (b, "/b"), (c, "/c")]:
                    assert request(peer, path) == (path + "|").encode()
                a.request("GET", "/wait")
                with ThreadPoolExecutor(1) as reader:
                    try:
                        assert reader.submit(server.stdout.readline).result(timeout=5).strip() == b"waiting"
                    except BaseException:
                        server.kill()
                        raise
                # Hold the handler past its deadline without collecting a
                # machine-dependent number of clock events in the trace.
                time.sleep(0.15)
                server.stdin.write(b"resume\n")
                server.stdin.flush()
                response = a.getresponse()
                assert response.status == 503 and response.read() == b"expired"
                assert request(b, "/drain", token="wrong", expected=401) == b"denied"
                c.sock.sendall(b"POST /one HTTP/1.1\r\nHost: test\r\nTransfer-Encoding: chunked\r\n\r\n"
                               b"1\r\n\xc3\r\n1\r\n\xa9\r\n0\r\n\r\n"
                               b"GET /two HTTP/1.1\r\nHost: test\r\nConnection: close\r\n\r\n")
                with c.sock.makefile("rb") as stream:
                    output = stream.read()
                assert output.count(b"200 OK") == 2 and b"/one|\xc3\xa9HTTP" in output, output
                assert output.endswith(b"/two|"), output
                drain(a, server, 8)
    if record:
        check_replay(app, [b"waiting", b"8"])
        assert b"server.cancelled\t31" in (app.parent / "http.ktr").read_bytes()


def idle_limits(app):
    with serve(app, workers=1, queue=1) as (server, address):
        with closing(client(address)) as first, closing(client(address)) as second:
            assert request(first, "/first") == b"/first|"
            assert request(second, "/second") == b"/second|"
            assert first.sock.recv(1) == b"", "queue did not release the idle peer"
            drain(second, server, 3)
    with serve(app, workers=1, idle=200) as (server, address):
        with closing(client(address)) as first, closing(client(address)) as second:
            assert request(first, "/idle") == b"/idle|"
            assert first.sock.recv(1) == b"", "idle socket used the longer request deadline"
            drain(second, server, 2)


def fragmented_reuse(app):
    # A peer can become readable with a partial header, or a whole
    # pipeline. Keep the same socket across both transitions.
    with serve(app, workers=1) as (server, address):
        with closing(client(address)) as peer:
            assert request(peer, "/initial") == b"/initial|"
            sock = peer.sock
            with sock.makefile("rb") as stream:
                sock.sendall(b"POST /fragment HTTP/1.1\r\nHost: test\r\nContent-Len")
                time.sleep(0.05)
                body = b"x" * 8192
                sock.sendall(b"gth: 8192\r\n\r\n" + body +
                             b"GET /final HTTP/1.1\r\nHost: test\r\nConnection: close\r\n\r\n")
                replies = stream.read()
            assert replies.count(b"200 OK") == 2, replies[:200]
            assert b"/fragment|" + body + b"HTTP" in replies and replies.endswith(b"/final|")
        with closing(client(address)) as last:
            drain(last, server, 4)


def connection_burst(app):
    # Accept can complete before the clients have written any data.
    # Keep one reader blocked while a burst takes several turns, then
    # prove the late peer can still finish its first request.
    with serve(app, workers=4, queue=16) as (server, address):
        with ExitStack() as stack:
            pending = stack.enter_context(socket.create_connection(("127.0.0.1", address), timeout=4))
            peers = [stack.enter_context(closing(client(address))) for _ in range(8)]
            for peer in peers:
                peer.connect()
            sockets = [peer.sock for peer in peers]
            for turn in range(3):
                paths = [f"/client-{i}/turn-{turn}" for i in range(len(peers))]
                for peer, path in zip(peers, paths):
                    peer.request("GET", path)
                for peer, path in reversed(list(zip(peers, paths))):
                    reply = peer.getresponse()
                    assert reply.status == 200 and reply.read() == (path + "|").encode()
                assert sockets == [peer.sock for peer in peers]
            pending.sendall(b"GET /late HTTP/1.1\r\nHost: test\r\nConnection: close\r\n\r\n")
            with pending.makefile("rb") as stream:
                assert stream.read().endswith(b"/late|")
            drain(peers[0], server, 26)


def saturation(app):
    with serve(app, workers=1, queue=1) as (server, address):
        endpoint = ("127.0.0.1", address)
        with socket.create_connection(endpoint, timeout=4) as first:
            first.sendall(b"POST /first HTTP/1.1\r\nHost: test\r\nContent-Length: 1\r\n\r\n")
            with socket.create_connection(endpoint, timeout=4) as queued:
                queued.sendall(b"GET /queued HTTP/1.1\r\nHost: test\r\nConnection: close\r\n\r\n")
                # Filling the waiting slot must preserve an already pipelined
                # request on the first connection.
                time.sleep(0.1)
                first.sendall(b"XGET /next HTTP/1.1\r\nHost: test\r\nConnection: close\r\n\r\n")
                with first.makefile("rb") as stream:
                    replies = stream.read()
                assert replies.count(b"200 OK") == 2 and b"/first|XHTTP" in replies, replies
                assert replies.endswith(b"/next|"), replies
                with queued.makefile("rb") as stream:
                    assert stream.read().endswith(b"/queued|")
        with closing(client(address)) as last:
            drain(last, server, 4)


def streams(app, record):
    with serve(app, workers=3, record=record) as (server, address):
        barrier = threading.Barrier(4, timeout=8)

        def two_streams(i):
            with closing(client(address)) as peer:
                path = f"/{i}"
                assert request(peer, path, body="first") == (path + "first").encode()
                before = peer.sock
                barrier.wait()
                assert request(peer, path, body="next") == (path + "next").encode()
                assert before and peer.sock in (before, None)

        with ThreadPoolExecutor(4) as pool:
            list(pool.map(two_streams, range(4)))
        out, err = server.communicate(timeout=5)
        assert server.returncode == 0 and out.strip() == b"8", (out, err)
    if record:
        check_replay(app, [b"8"])


def invalid_settings(app):
    for name, value in [("WORKERS", "33"), ("QUEUE", "0"), ("IDLE_TIMEOUT_MS", "-1"),
                        ("HANDLER_TIMEOUT_MS", "300001")]:
        key = "KRYGO_HTTP_" + name
        run = subprocess.run([app, "--allow-listen", ADDR], cwd=app.parent,
                             env={**os.environ, key: value}, timeout=5, capture_output=True, check=True)
        assert key.encode() in run.stdout and b"listening" not in run.stderr, run


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        app = build(Path(tmp), APP)
        invalid_settings(app)
        worker_lifetime(app)
        idle_limits(app)
        fragmented_reuse(app)
        connection_burst(app)
        saturation(app)
        for record in (False, True):
            persistent(app, record)
    with tempfile.TemporaryDirectory() as tmp:
        stream_app = build(Path(tmp), STREAM)
        for record in (False, True):
            streams(stream_app, record)
    print("HTTP pool, idle eviction, cancellation, drain, authenticated routing and streams verified")
    import services14
    services14.main()
