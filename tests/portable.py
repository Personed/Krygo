"""Krygo 1.2 integration on every native CI runner."""
import os
from pathlib import Path
import shutil
import socket
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor

ROOT = Path(__file__).resolve().parents[1]
EXT = ".exe" if os.name == "nt" else ""
CLI = ROOT / "target/release" / ("krygo" + EXT)
ADDRESS = "127.0.0.1:0"


def execute(root, *args, data=b'', fail=False):
    r = subprocess.run(args, cwd=root, input=data, capture_output=True, timeout=100)
    assert (r.returncode != 0) == fail, (args, r.returncode, r.stdout[-200:], r.stderr[-2000:])
    return r.stderr if fail else r.stdout


def replay(root):
    cup = ROOT / "examples/vertice"
    season = (cup / "season.txt").read_bytes()
    session = ROOT / 'examples/session.kg'
    for backend, other in [('host', 'rust'), ('rust', 'host')]:
        trace = root / (backend + '-clock.ktr')
        observed = execute(root, CLI, 'run', session, '--target', backend, '--record', trace,
                           data='José\n'.encode())
        assert execute(root, CLI, 'replay', session, trace, '--target', other) == observed
        execute(root, CLI, 'trace', 'verify', trace)
    logs = []
    for backend, other in [('host', 'rust'), ('rust', 'host')]:
        log = root / (backend + '.ktr')
        saves = root / 'data'
        saves.mkdir()
        out = execute(root, CLI, "run", cup, "--target", backend, "--record", log,
                      "--allow-read", saves, "--allow-write", saves, data=season)
        assert b"13350" in out and (saves / 'profile.json').stat().st_size > 0
        shutil.rmtree(saves)
        assert execute(root, CLI, "replay", cup, log, "--target", other) == out
        assert not saves.exists()
        assert b"valid trace" in execute(root, CLI, "trace", "verify", log)
        assert b"13350" not in execute(root, CLI, "trace", "inspect", log)
        assert b"13350" in execute(root, CLI, "trace", "inspect", log, "--show-values")
        logs.append(log)
    assert b"match" in execute(root, CLI, "trace", "diff", *logs)
    src = root / 'console.kg'
    src.write_text('fn main() uses Console {\n print(input())\n print(true)\n print(43)\n}\n')
    app = root / ('console' + EXT)
    plain = root / ('plain' + EXT)
    execute(root, CLI, 'build', src, '--target', 'host', '--incremental', 'cache', '-o', plain)
    assert b'--with-replay' in execute(root, plain, '--record', 'unused.ktr', fail=True)
    assert not (root/'unused.ktr').exists()
    execute(root, CLI, 'build', src, '--target', 'host', '--with-replay',
            '--incremental', 'cache', '-o', app)
    execute(root, CLI, 'build', src, '--target', 'wasm', '--with-replay', fail=True)
    execute(root, CLI, 'run', session, '--target', 'host', data=b'Ana\n')
    data = 'São Paulo 🏁\0\r\n'.encode()
    execute(root, app, '--record', 'one.ktr', data=data)
    execute(root, app, '--record', 'one.ktr', data=data, fail=True)
    execute(root, app, '--replay', 'one.ktr', '--allow-read', '.', fail=True)
    log = (root/'one.ktr').read_bytes()
    modified = log.replace(b'out\t3433', b'out\t3434')
    (root/'two.ktr').write_bytes(modified)
    assert b"event 4" in execute(root, CLI, "trace", "diff", "one.ktr", "two.ktr", fail=True)
    for target in ['host', 'rust']:
        assert b"line 4:" in execute(root, CLI, "replay", src, "two.ktr", "--target", target, fail=True)
    for bad in [log[:-6], log+b'out\t\n', log.replace(b'in\t', b'in\tz'),
                log.replace(b'end\t', b'end\tff'), log.replace(b'out\t',b'bad\t')]:
        (root/'bad.ktr').write_bytes(bad)
        execute(root, CLI, 'trace', 'verify', 'bad.ktr', fail=True)
        execute(root, app, '--replay', 'bad.ktr', fail=True)


def service(root, stream):
    mode = 'stream' if stream else 'persistent'
    src = root / (mode + '.kg')
    if stream:
        shutil.copyfile(ROOT / 'examples/stream.kg', src)
    else:
        src.write_text('''import std::http
fn reply(r: HttpRequest) -> HttpReply {
    return http::text(200, r.body)
}
fn main() uses Listen, Console {
    print(http::serve_keep_alive("127.0.0.1:0", 2, reply).unwrap_or(-1))
}''')
    binary = root / (mode + EXT)
    log = mode + '.ktr'
    execute(root, CLI, 'build', src, '-o', binary)
    server = subprocess.Popen([binary, '--record', log, '--allow-listen', ADDRESS], cwd=root,
                              stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                              env=dict(os.environ, KRYGO_HTTP_TIMEOUT_MS='3000'))
    try:
        with ThreadPoolExecutor(1) as pool:
            line = pool.submit(server.stderr.readline)
            try:
                port = int(line.result(timeout=10).rsplit(b':', 1)[1])
            except BaseException:
                server.kill()
                raise
        with socket.create_connection(('127.0.0.1', port), timeout=8) as conn:
            # Pipeline two frames, including a UTF-8 scalar across chunks.
            conn.sendall(b'POST /one HTTP/1.1\r\nHost: test\r\nTransfer-Encoding: chunked\r\n\r\n'
                         b'1\r\n\xc3\r\n1\r\n\xa9\r\n0\r\n\r\n'
                         b'GET /two HTTP/1.1\r\nHost: test\r\nConnection: close\r\n\r\n')
            with conn.makefile("rb") as f:
                raw = f.read()
            assert raw.count(b'200 OK') == 2 and raw.count(b'Connection: keep-alive') == 1, raw
            assert raw.count(b'Connection: close') == 1
            if stream:
                assert raw.count(b'Transfer-Encoding: chunked') == 2
                for name in [b'/one', b'/two']:
                    assert b'6\r\nOl\xc3\xa1, \r\n4\r\n'+name+b'\r\n0\r\n\r\n' in raw,raw
            else:
                assert b'\r\n\r\n\xc3\xa9HTTP' in raw
        out,err = server.communicate(timeout=8)
        assert server.returncode==0 and out.strip()==b'2', (out,err)
        execute(root, CLI,'trace','verify',log)
        assert execute(root,binary,'--replay',log)==out
    finally:
        if server.poll() is None:
            server.kill()
            server.wait()


def main():
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp)
        for target in ['wasm', {'win32':'pe','darwin':'macho'}.get(sys.platform,'elf')]:
            out=execute(root,CLI,'run',ROOT/'examples/native/driver.kg','--target',target)
            assert out.decode().splitlines()==['João','Tóquio','25'],out
        (root/'cancel.kg').write_text('''import std::task
fn worker() -> Int {
    while !task::cancelled() {}
    return 42
}
fn main() uses Console {
    let job = task::spawn(worker())
    task::cancel(job)
    print(task::join(job))
    print(task::join(job))
}''')
        assert execute(root, CLI,'run','cancel.kg').splitlines()==[b'42',b'42']
        replay(root)
        service(root, False)
        service(root, True)
        print("Portable replay, task cancellation, chunked streaming and persistence verified")


if __name__ == "__main__":
    main()
