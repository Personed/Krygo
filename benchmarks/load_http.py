"""Use the same loopback clients and response checks for both binaries."""
import asyncio
from contextlib import contextmanager
import math
import os
import ssl
import subprocess
from time import perf_counter_ns

SERVICE = '''import std::http
fn answer(req: HttpRequest) -> HttpReply {
    if req.headers["authorization"].unwrap_or("") != "Bearer test-only" {
        return http::text(401, "denied")
    }
    return http::text(200, req.path)
}
fn main() uses Console, Listen {
    match http::serve_keep_alive("127.0.0.1:0", 0, answer) {
        Ok(n) => { print(n) }
        Err(e) => { print(e) }
    }
}
'''
STREAM = '''import std::http
fn next(req: HttpRequest, i: Int) -> String {
    if i < 16 { return req.path }
    return ""
}
fn main() uses Console, Listen {
    match http::serve_stream("127.0.0.1:0", 0, next) {
        Ok(n) => { print(n) }
        Err(e) => { print(e) }
    }
}
'''
CONFIG = dict(KRYGO_HTTP_WORKERS="4", KRYGO_HTTP_QUEUE="1024",
              KRYGO_HTTP_IDLE_TIMEOUT_MS="10000")
HOST = "127.0.0.1"


def certificate(work):
    key, cert, config = (work / name for name in ("key.pem", "cert.pem", "req.cnf"))
    config.write_text("[req]\nprompt=no\ndistinguished_name=dn\nx509_extensions=ext\n"
                      "[dn]\nCN=localhost\n[ext]\nsubjectAltName=DNS:localhost\n"
                      "basicConstraints=critical,CA:TRUE\n")
    subprocess.run(["openssl", "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "1",
                    "-config", config, "-keyout", key, "-out", cert],
                   check=True, capture_output=True, timeout=30)
    ctx = ssl.create_default_context(cafile=str(cert))
    ctx.minimum_version = ssl.TLSVersion.TLSv1_3
    ctx.set_alpn_protocols(["http/1.1"])
    return ctx, ["--tls-cert", cert, "--tls-key", key]


@contextmanager
def server(binary, label, args):
    import psutil
    env = {k: v for k, v in os.environ.items() if not k.startswith("KRYGO_HTTP_")}
    if label in ("before", "after"):
        env.update(CONFIG)
    with subprocess.Popen([binary, "--allow-listen", HOST + ":0", *args],
                          env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as proc:
        try:
            line = proc.stderr.readline().decode().strip()
            if not line.startswith("krygo: listening on "):
                raise ValueError(f"Server failed to start: {line} {proc.poll()}")
            yield int(line.rsplit(":", 1)[1]), psutil.Process(proc.pid)
            if proc.poll() is not None:
                raise ValueError(proc.communicate())
        finally:
            if proc.poll() is None:
                proc.kill()
                proc.wait()


def request(keep, token=b"test-only"):
    return (b"GET /health HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer " +
            token + b"\r\nConnection: " + (b"keep-alive" if keep else b"close") + b"\r\n\r\n")


async def response(reader, stream=False, denied=False):
    header = await reader.readuntil(b"\r\n\r\n")
    status = b"401" if denied else b"200"
    if not header.startswith(b"HTTP/1.1 " + status + b" "):
        raise ValueError(f"Unexpected HTTP status {header!r}")
    if stream:
        if b"transfer-encoding: chunked" not in header.lower():
            raise ValueError("Expected chunks")
        for _ in range(16):
            if int(await reader.readline(), 16) != 7 or await reader.readexactly(9) != b"/health\r\n":
                raise ValueError("Incorrect stream body")
        if await reader.readexactly(5) != b"0\r\n\r\n":
            raise ValueError("Missing final chunk")
    else:
        body = b"denied" if denied else b"/health"
        if (b"content-length: " + str(len(body)).encode() + b"\r\n" not in header.lower()
                or await reader.readexactly(len(body)) != body):
            raise ValueError("Unexpected response body")


async def connect(port, tls=None):
    options = dict(ssl=tls, server_hostname="localhost") if tls else {}
    r, w = await asyncio.open_connection(HOST, port, **options)
    if tls:
        channel = w.get_extra_info("ssl_object")
        if channel.version() != "TLSv1.3" or channel.selected_alpn_protocol() != "http/1.1":
            raise ValueError("Expected TLS 1.3 and HTTP/1.1")
    return r, w


async def client(port, tls, stream, turns, denied=False):
    start = perf_counter_ns()
    reader, writer = await connect(port, tls)
    try:
        for i in range(turns):
            writer.write(request(i + 1 < turns, b"invalid" if denied else b"test-only"))
            await writer.drain()
            await response(reader, stream, denied)
        return perf_counter_ns() - start
    finally:
        writer.close()


async def burst(port, tls, stream, n, turns):
    start = perf_counter_ns()
    times = await asyncio.gather(*(client(port, tls, stream, turns) for _ in range(n)))
    elapsed = perf_counter_ns() - start
    return dict(p95_session_ns=sorted(times)[math.ceil(0.95*n)-1],
                ns_per_request=round(elapsed/(n*turns)))


async def idle_peer(port):
    reader, writer = await connect(port)
    try:
        writer.write(request(True))
        await writer.drain()
        await response(reader)
        close = asyncio.get_running_loop().call_later(0.250, writer.close)
        try:
            return dict(second_client_ns=await client(port, None, False, 1))
        finally:
            close.cancel()
    finally:
        writer.close()


async def sustained(port, proc):
    samples = []
    for _ in range(9):
        reader, writer = await connect(port)
        try:
            for _ in range(32):
                writer.write(request(True)*32)
                await writer.drain()
                for _ in range(32):
                    await response(reader)
            samples.append(proc.memory_info().rss)
        finally:
            writer.close()
    growing = (samples[-1] - samples[0] > 8*1024*1024 and
               sum(b > a for a, b in zip(samples, samples[1:])) >= 6)
    if growing:
        print("::warning title=Server RSS::Sustained growth across 8192 requests")
    return dict(rss_bytes=samples, requests_per_sample=1024, growth_warning=growing)


def http(work, compilers, data, build, paired):
    if os.name == "posix":
        import resource
        soft, hard = resource.getrlimit(resource.RLIMIT_NOFILE)
        if soft < 1024:
            resource.setrlimit(resource.RLIMIT_NOFILE, (1024, hard))
    ctx, flags = certificate(work)
    data["http"] = dict(before_env=CONFIG, after_env=CONFIG, idle_ms=250, memory={}, turns={})
    with asyncio.Runner() as loop:
        def run(job):
            return loop.run(asyncio.wait_for(job, timeout=90))

        for kind, clients, turns, tls in [
            ("persistent", (1, 8, 32, 128, 512), 3, None),
            ("streams", (32,), 1, None),
            ("https-bearer", (8,), 2, ctx),
        ]:
            stream = kind == "streams"
            apps = build(work, compilers, kind, STREAM if stream else SERVICE,
                         *(["--tls"] if tls else []))
            data["http"]["turns"][kind] = turns
            args = flags if tls else []
            if not stream:
                for label, binary in apps.items():
                    with server(binary, label, args) as (port, proc):
                        run(client(port, tls, False, 1, denied=True))
                        if not tls:
                            data["http"]["memory"][label] = run(sustained(port, proc))

            def sample(label, _):
                with server(apps[label], label, args) as (port, _proc):
                    if not count:
                        return run(idle_peer(port))
                    return run(burst(port, tls, stream, count, turns))

            if kind == "persistent":
                def serial(label, _):
                    with server(apps[label], "serial", args) as (port, _proc):
                        return run(burst(port, tls, stream, count, turns))
                for count in (1, 32):
                    paired(data, f"serial-{count}", serial, 4)
            for count in clients:
                paired(data, f"{kind}-{count}", sample, 4)
            if kind == "persistent":
                count = 0
                paired(data, "idle-250ms", sample, 6)
