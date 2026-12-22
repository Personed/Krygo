"""Bounded parallel HTTP, task ancestry, method grants and the 1.4 standard modules."""
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from contextlib import closing, contextmanager
from http.client import HTTPConnection
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import threading
import time

from server import ADDR, CLI, port

LIBRARY = r'''
import std::random
import std::uuid
import std::regex as re
import std::url
import std::csv
import std::testing
import std::sync
import std::task
fn positive(x: Int) -> Bool { return x > 0 }
fn increment(x: Int) -> Int { return x + 1 }
fn wait() -> Bool {
    while !task::cancelled() {}
    return true
}
fn parent() -> Bool { return task::join(task::spawn(wait())) }
fn nested(x: Int) -> Int {
    if wait() { return x }
    return -1
}
fn family() -> List<Int> {
    let results = task::map([2, 3, 4], nested)
    return task::batch(results, 2, nested)
}

test "portable deterministic samples and identifiers" {
    assert_eq(random::next(17), -9186087665489710237)
    assert_eq(random::range(17, -3, 5), Ok(0))
    assert_eq(random::range(17, 7, 8), Ok(7))
    assert(!random::range(17, 3, 3).is_ok())
    for seed in 0..100 {
        let n = random::range(seed, -9223372036854775808, 9223372036854775807)
        assert(n.is_ok())
        assert_eq(uuid::parse(uuid::from_seed(seed)), Ok(uuid::from_seed(seed)))
    }
    assert_eq(uuid::from_seed(17), "808475f0-2ee3-8363-9d71-3761adfd2070")
    assert_eq(uuid::parse("ABC9E51B-B413-48A6-BDDA-2F89E93A88B3"), Ok("abc9e51b-b413-48a6-bdda-2f89e93a88b3"))
    assert(!uuid::parse("not a UUID").is_ok())
}

test "UTF-8, anchors, leftmost-longest and bounded regular expressions" {
    assert_eq(re::find("a|ab+", "Xabbb "), Ok(Some("abbb")))
    assert_eq(re::find("[^A-Z]+", "Aé🏁B"), Ok(Some("é🏁")))
    assert_eq(re::is_match("^p\\d+\\s[a-zA-Z_]+$", "p42 Blue"), Ok(true))
    assert_eq(re::is_match("^p\\d+$", "p42!"), Ok(false))
    assert_eq(re::find("z+", "ab"), Ok(None))
    assert_eq(re::find("(a?)*", "bb"), Ok(Some("")))
    assert_eq(re::is_match("^(a+)+b$", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaac"), Ok(false))
    for bad in ["[a", "(a", "[z-a]", "++", "a?*", "\\1", "[]"] {
        assert(!re::is_match(bad, "sample").is_ok())
    }
}

test "URL components and strict CSV round trips" {
    assert_eq(url::decode(url::encode("olá+/?€")), Ok("olá+/?€"))
    assert_eq(url::encode("/ a~"), "%2F%20a~")
    assert_eq(url::decode("+"), Ok("+"))
    assert(!url::decode("%FF").is_ok())
    assert(!url::decode("%0").is_ok())
    assert_eq(url::path("https://example.com/hello?d=1"), Ok("/hello"))
    assert_eq(url::query("https://example.com?d=1"), Ok("d=1"))
    assert_eq(url::origin("https://sample.test:8443/?x"), Ok("https://sample.test:8443"))
    assert(!url::origin("http://user@host.test/").is_ok())
    let lines = [["a", "β,"], ["\"", "C\r\n"], ["", ""]]
    assert_eq(csv::parse(csv::stringify(lines).unwrap_or("")), Ok(lines))
    assert_eq(csv::parse("a,b\n\"hi, there\",\n"), Ok([["a","b"], ["hi, there",""]]))
    assert_eq(csv::parse(""), Ok([]))
    assert(!csv::stringify([[]]).is_ok())
    for bad in ["a\"b", "\"x", "\"x\"y", "a\rb"] { assert(!csv::parse(bad).is_ok()) }
}

test "task group and parameterized tests" {
    assert_eq(testing::cases([], positive), Ok(0))
    assert_eq(testing::cases([1, 2, 3], positive), Ok(3))
    assert_eq(testing::cases([1, 0, -1], positive), Err("case 2 failed"))
    let group = [task::spawn(increment(1)), task::spawn(increment(4))]
    assert_eq(sync::join_all(group), [2, 5])
    assert_eq(sync::join_all(group), [2, 5])
    let root = task::spawn(parent())
    assert_eq(sync::cancel_and_join([root]), [true])
    let another = task::spawn(parent())
    sync::cancel_all([another])
    assert(task::join(another))
    let tree = task::spawn(family())
    assert_eq(sync::cancel_and_join([tree]), [[2, 3, 4]])
    assert(!task::cancelled())
}
'''

NETWORK = '''
import std::http
import std::task
fn fetch_url(url: String) -> Bool uses Network { return http::get(url).is_ok() }
fn main() uses Console, Network {
    let url = "BASE/hello"
    print(fetch_url(url))
    print(http::post(url, "test").is_ok())
    print(task::batch([url], 1, fetch_url)[0].unwrap_or(false))
}
'''

SERVICE = '''
import std::http
fn route(req: HttpRequest) -> HttpReply {
    if req.path == "/invalid" {
        return HttpReply(status: 200, headers: {"Connection":"keep-alive"}, body:"bad")
    }
    return http::text(200, "{req.path}|{req.query}|{req.body}")
}
fn main() uses Console, Listen {
    match http::serve_parallel("127.0.0.1:0", LIMIT, route) {
        Ok(n) => { print(n) }
        Err(message) => { print(message) }
    }
}
'''


def run(root, *cmd, failed=False, env=None):
    r = subprocess.run(cmd, cwd=root, capture_output=True, timeout=120, env=env)
    assert (r.returncode != 0) == failed, (cmd, r.stdout[-500:], r.stderr[-3500:])
    return r


def build(root, name, source):
    binary = root / (name + (".exe" if os.name == "nt" else ""))
    (root / "main.kg").write_text(source, encoding="utf-8")
    run(root, CLI, "build", "main.kg", "-o", binary)
    return binary


def library(root):
    (root / "main.kg").write_text(LIBRARY, encoding="utf-8")
    assert b"4 passed" in run(root, CLI, "test", "main.kg").stdout
    for code, source in [
        ("E091", SERVICE.replace("LIMIT", "1").replace("-> HttpReply {", "-> HttpReply uses Clock {")),
        ("E090", LIBRARY.replace("testing::cases([1, 2, 3], positive)", "testing::cases([1, 2, 3], increment)")),
        ("E090", LIBRARY.replace("sync::join_all(group)", "sync::join_all([1])")),
    ]:
        (root / "main.kg").write_text(source, encoding="utf-8")
        assert code.encode() in run(root, CLI, "check", "main.kg", failed=True).stderr


def network(root):
    observed = Counter()

    class Handler(BaseHTTPRequestHandler):
        def do_GET(self):
            if self.command == "POST":
                assert self.rfile.read(4) == b"test"
            observed[self.command] += 1
            self.send_response(200)
            self.send_header("Content-Length", "2")
            self.end_headers()
            self.wfile.write(b"ok")

        do_POST = do_GET

        def log_message(self, *_):
            pass

    with ThreadingHTTPServer(("127.0.0.1", 0), Handler) as httpd:
        origin = f"http://127.0.0.1:{httpd.server_port}"
        app = build(root, "network", NETWORK.replace("BASE", origin))
        thread = threading.Thread(target=httpd.serve_forever)
        thread.start()
        try:
            for flag, expected in [("--allow-net-get", [b"true", b"false", b"true"]),
                                   ("--allow-net-post", [b"false", b"true", b"false"])]:
                live = run(root, app, flag, origin, "--record", flag[2:] + ".ktr")
                assert live.stdout.splitlines() == expected, live
                assert b"expected --allow-net" in run(root, app, flag, origin + "/", failed=True).stderr
            combined = run(root, CLI, "run", "main.kg", "--allow-net-get", origin,
                           "--allow-net-post", origin)
            assert combined.stdout.splitlines() == [b"true"] * 3, combined
            assert observed == {"GET": 4, "POST": 2}, observed
        finally:
            httpd.shutdown()
            thread.join()
    replay = run(root, app, "--replay", "allow-net-post.ktr")
    assert replay.stdout == live.stdout and b"replay verified" in replay.stderr, replay


@contextmanager
def serve(root, app, record=False, **settings):
    env = {k: v for k, v in os.environ.items() if not k.startswith("KRYGO_HTTP_")}
    env.update({"KRYGO_HTTP_METRICS": "1", "KRYGO_HTTP_WORKERS": "3", "KRYGO_HTTP_QUEUE": "8"})
    env.update({"KRYGO_HTTP_" + k: str(v) for k, v in settings.items()})
    args = ["--record", "http.ktr"] if record else []
    child = subprocess.Popen([app, "--allow-listen", ADDR, *args], cwd=root, env=env,
                             stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    try:
        yield child, port(child)
    finally:
        if child.poll() is None:
            child.kill()
            child.communicate(timeout=5)


def metrics(child, count):
    out, err = child.communicate(timeout=12)
    assert child.returncode == 0 and out.strip() == str(count).encode(), (out, err)
    report = json.loads(err.split(b"krygo http: ")[-1])
    assert report["final"] and report["requests"] == count, report
    assert report["requests_per_second"] > 0 and report["p95_us"] >= 0, report
    return report


def parallel(root):
    app = build(root, "serve", SERVICE.replace("LIMIT", "12"))
    for record in (False, True):
        with serve(root, app, record) as (child, address):
            barrier = threading.Barrier(4, timeout=10)

            def peer(i):
                with closing(HTTPConnection("127.0.0.1", address, timeout=10)) as client:
                    client.connect()
                    first = client.sock
                    for turn in range(3):
                        barrier.wait()
                        assert client.sock is first
                        body = "first" if turn == 0 else ""
                        query = f"peer={i}" if turn == 0 else ""
                        client.request("POST", f"/{turn}?{query}", body=body)
                        response = client.getresponse()
                        assert response.status == 200
                        assert response.read() == f"/{turn}|{query}|{body}".encode()

            with ThreadPoolExecutor(4) as pool:
                list(pool.map(peer, range(4)))
            if record:
                out, err = child.communicate(timeout=10)
                assert out.strip() == b"12" and not err, (out, err)
            else:
                stats = metrics(child, 12)
                assert stats["parallel"] == 12 and stats["reused"] == 8, stats
                assert 0 < stats["workers_peak"] <= 3 and stats["queue_peak"] <= 8, stats
                assert stats["worker_jobs"] >= 12 and not stats["rejected"], stats
    result = run(root, app, "--replay", "http.ktr", env=dict(os.environ, KRYGO_HTTP_WORKERS="bad"))
    assert result.stdout.strip() == b"12" and b"replay verified" in result.stderr


def queue_bound(root):
    app = build(root, "bound", SERVICE.replace("LIMIT", "2"))
    for key, value in [("KRYGO_HTTP_METRICS", "2"), ("KRYGO_HTTP_QUEUE_TIMEOUT_MS", "0")]:
        result = run(root, app, "--allow-listen", ADDR, env=dict(os.environ, **{key: value}))
        assert key.encode() in result.stdout, result
    with serve(root, app, WORKERS=1, QUEUE=1, QUEUE_TIMEOUT_MS=50) as (child, address):
        endpoint = ("127.0.0.1", address)
        with socket.create_connection(endpoint, timeout=8) as partial:
            partial.sendall(b"POST /first HTTP/1.1\r\nHost: test\r\nContent-Length: 1\r\nConnection: close\r\n\r\n")
            with socket.create_connection(endpoint, timeout=8) as queued:
                queued.sendall(b"GET /queued HTTP/1.1\r\nHost: test\r\nConnection: close\r\n\r\n")
                time.sleep(0.35)
                partial.sendall(b"X")
                with partial.makefile("rb") as stream:
                    assert stream.read().endswith(b"/first||X")
                with queued.makefile("rb") as stream:
                    assert stream.read().startswith(b"HTTP/1.1 503")
        stats = metrics(child, 2)
        assert stats["rejected"] == stats["parallel"] == stats["queue_peak"] == 1, stats
    with serve(root, app) as (child, address):
        with socket.create_connection(("127.0.0.1", address), timeout=8) as stream:
            stream.sendall(b"GET /first HTTP/1.1\r\nHost: test\r\n\r\n"
                           b"GET /invalid HTTP/1.1\r\nHost: test\r\n\r\n")
            with stream.makefile("rb") as reply:
                raw = reply.read()
            assert raw.count(b"HTTP/1.1 ") == 2 and b"/first||HTTP/1.1 500" in raw, raw
        assert metrics(child, 2)["reused"] == 1


def main():
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        library(root)
        network(root)
        parallel(root)
        queue_bound(root)
    print("Krygo 1.4 modules, nested cancellation, method grants and parallel handlers verified")


if __name__ == "__main__":
    main()
