"""Krygo 1.3 offline reports, partial replay, command input and worker checks."""
import json
import os
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
EXT = ".exe" if os.name == "nt" else ""
CLI = Path(os.environ.get("KRYGO_BIN", ROOT / "target/release" / ("krygo" + EXT))).resolve()


def run(*args, data=b"", fail=False):
    result = subprocess.run(args, input=data, capture_output=True, timeout=120)
    assert (result.returncode != 0) == fail, (args, result.returncode, result.stderr[-1200:])
    return result


def frame(text):
    return f"{len(text.encode())}:{text}"


def recording(events):
    return ("krygo-trace 1\n" + "".join(
        f"{kind}\t{value.encode().hex()}\n" for kind, value in events
    ) + "end\t\n").encode()


def reports():
    secret = "SENSITIVE-🏎\r\n\x00"
    worker = "fs.read\t" + frame(frame(secret) + "-" + secret)
    nested = "task.item\t" + frame(worker)
    events = [
        ("in", secret), ("env.get", frame(secret) + "+" + secret),
        ("task.batch", "batch_timeout:1:1:500"),
        ("task.deadline", "false"), ("task.item", nested),
        ("task.deadline", "true"), ("task.cancelled", "true"),
        ("server.cancelled", "0"), ("bytes.read", frame(secret) + "+00ff"),
        ("bytes.write", frame(secret) + frame("ff00") + "+"),
        ("http.post", frame(secret) + frame(secret) + "-" + secret),
        ("time.sleep", frame("12") + "+"), ("out", secret),
    ]
    data = recording(events)
    Path("report.ktr").write_bytes(data)
    export = [CLI, "trace", "export", "report.ktr"]
    run(*export, fail=True)
    run(*export, "--redacted", "--show-values", fail=True)
    raw = run(*export, "--redacted").stdout
    assert b"SENSITIVE" not in raw and secret.encode().hex().encode() not in raw
    report = json.loads(raw)
    assert report["redacted"] and report["events"] == len(events)
    assert report["errors"] == 2 and report["nested"] == 2
    assert report["bytes"] == sum(len(value.encode()) for _, value in events)
    assert report["timeline"][4] == {
        "event": 5, "kind": "task.item", "nested": 2, "errors": 1, "bytes": len(nested.encode())}
    run(CLI, "trace", "export", "--redacted", "report.ktr", "-o", "public.json")
    assert Path("public.json").read_bytes() == raw
    run(*export, "--redacted", "-o", "public.json", fail=True)
    run(*export, "--redacted", "-o", "report.ktr", fail=True)
    assert Path("report.ktr").read_bytes() == data
    run(CLI, "trace", "verify", "public.json", fail=True)
    stats = json.loads(run(CLI, "trace", "stats", "report.ktr", "--json").stdout)
    assert stats == {k: v for k, v in report.items() if k != "timeline"}
    assert b"task.deadline\t2" in run(CLI, "trace", "stats", "report.ktr").stdout
    page = [CLI, "trace", "timeline", "report.ktr", "--from", "5", "--limit", "2"]
    assert json.loads(run(*page, "--json").stdout)["timeline"] == report["timeline"][4:6]
    listing = run(*page).stdout
    assert b"5\ttask.item" in listing and b"7\ttask.cancelled" not in listing
    assert b"SENSITIVE" not in listing
    run(*page, "--limit", "1", fail=True)
    run(CLI, "trace", "timeline", "report.ktr", "--from", "0", fail=True)
    malformed = [
        ("bytes.read", "1:x+0z"), ("time.sleep", "1:0+bad"), ("server.cancelled", "2"),
        ("task.deadline", "unknown"), ("task.item", "SENSITIVE\t0:"),
        ("task.batch", "batch_timeout:2:2:-1"), ("SENSITIVE", "hidden"),
    ]
    for wrong in [data + b"trailing\n", data[:-5], *(recording(events + [e]) for e in malformed)]:
        Path("report.ktr").write_bytes(wrong)
        result = run(*export, "--redacted", "-o", "broken.json", fail=True)
        assert b"SENSITIVE" not in result.stderr and not Path("broken.json").exists()
        assert not run(*page, fail=True).stdout
    Path("report.ktr").write_bytes(recording([]))
    assert json.loads(run(*export, "--redacted").stdout)["events"] == 0
    Path("full.ktr").write_bytes(data.replace(b"\n", b"\r\n"))
    run(CLI, "trace", "verify", "full.ktr")
    for left, right in [("report.ktr", "full.ktr"), ("full.ktr", "report.ktr")]:
        diff = run(CLI, "trace", "diff", left, right, fail=True)
        assert b"event 1" in diff.stderr and b"SENSITIVE" not in diff.stderr


def controls():
    Path("session.kg").write_text('''import std::fs
fn main() uses Console, Clock, FileRead {
    print("start")
    let who = input()
    let stamp = now_ms()
    let item = fs::read("seed").unwrap_or("missing")
    print("{who} {item}")
    print(stamp)
    print(true)
}
''', encoding="utf-8")
    Path("seed").write_bytes(b"hidden")
    live = run(CLI, "run", "session.kg", "--record", "session.ktr", "--allow-read", ".",
               data=b"reader\n").stdout
    assert live.startswith(b"start\nreader hidden\n")
    Path("seed").unlink()
    source = Path("session.ktr").read_bytes()
    assert b"fs.read\t" in source
    Path("different.ktr").write_bytes(source.replace(b"73656564", b"73656565", 1))
    Path("output.ktr").write_bytes(source.replace(b"out\t74727565", b"out\t66616c7365"))
    replay = [CLI, "replay", "session.kg", "session.ktr"]
    for bad in ["0", "-1", "+2", "12x", "18446744073709551616"]:
        run(*replay, "--until", bad, fail=True)
    for bad in [["--step", "--step"], ["--until", "1", "--until", "2"], ["--allow-read", "."]]:
        run(*replay, *bad, fail=True)
    for target in ["host", "rust"]:
        limited = run(*replay, "--step", "--target", target, "--until", "4", data=b"\n\r\n\n\n")
        assert limited.stdout == b"start\n"
        assert b"event 4 fs.read at line 6:" in limited.stderr
        assert b"event 5" not in limited.stderr and b"partial replay" in limited.stderr
        assert b"hidden" not in limited.stderr and b"reader" not in limited.stderr
        app = Path(target + EXT).resolve()
        flags = ["--with-replay"] if target == "host" else []
        run(CLI, "build", "session.kg", "--target", target, *flags, "-o", app)
        direct = [app, "--replay", "session.ktr"]
        for n in range(1, 8):
            result = run(*direct, "--until", str(n))
            assert result.stdout == b"".join(live.splitlines(keepends=True)[:max(1, n - 3)])
            assert f"stopped after {n} event".encode() in result.stderr
            assert b"verified" not in result.stderr
        run(*direct, "--until", "8", fail=True)
        run(*direct, "--step", "--allow-read", ".", fail=True)
        run(app, "--step", "--record", "invalid.ktr", fail=True)
        assert not Path("invalid.ktr").exists()
        assert b"end of replay commands" in run(*direct, "--step", fail=True).stderr
        stopped = run(*direct, "--step", data=b"q\n")
        assert stopped.stdout == b"" and b"stopped after 0 events" in stopped.stderr
        full = run(*direct, "--step", data=b"bad\n\nc\n")
        assert full.stdout == live and b"verified (7 events)" in full.stderr
        assert b"unknown replay command" in full.stderr and b"event 3" not in full.stderr
        # A command can span input buffers. Ignore its entire invalid line,
        # then accept a CRLF step and a final command without a newline.
        commands = run(*direct, "--step", data=b"c" * 32768 + b"\n\r\nq")
        assert commands.stdout == b"start\n" and b"stopped after 1 event" in commands.stderr
        assert commands.stderr.count(b"unknown replay command") == 1
        if target == "rust":
            for bad in ["+1", "0", "-1", "1x", "18446744073709551616"]:
                run(*direct, "--until", bad, fail=True)
            # Programs without network and environment imports must still
            # validate the corresponding grants at startup.
            for flag, value in [("--allow-env", "1BAD"), ("--allow-env", "X="),
                                ("--allow-net", "http://example.com/"),
                                ("--allow-net", "http://example.com?key"),
                                ("--allow-net", "http://example.com:0")]:
                assert flag.encode() in run(app, flag, value, fail=True).stderr
        for path, n, loc in [("different.ktr", "4", b"line 6:"), ("output.ktr", "7", b"line 9:")]:
            run(app, "--replay", path, "--until", str(int(n) - 1))
            mismatch = run(app, "--replay", path, "--until", n, fail=True)
            assert loc in mismatch.stderr and b"partial replay" not in mismatch.stderr
        # Cross the C11 inline buffer boundary in the middle of a UTF-8 scalar.
        large = b"x" * 255 + "🏁".encode() * 512 + b"\x00end\n"
        large_log = target + "-long.ktr"
        long_output = run(app, "--record", large_log, data=large).stdout
        assert large[:-1] in long_output
        assert run(app, "--replay", large_log).stdout == long_output
        assert run(app, "--replay", large_log, "--until", "5").stdout == b"start\n" + large[:-1] + b" missing\n"
    assert run(*replay, "--until", "1", "--target", "native").stdout == b"start\n"


def workers():
    Path("jobs.kg").write_text('''import std::fs
import std::task
fn load(name: String) -> String uses FileRead {
    return fs::read(name).unwrap_or("missing")
}
fn main() uses Console, FileRead {
    let items = task::batch(["a", "b"], 2, load)
    for item in items { print(item) }
}
''', encoding="utf-8")
    app = Path("jobs" + EXT).resolve()
    run(CLI, "build", "jobs.kg", "-o", app)
    run(app, "--record", "jobs.ktr")
    page = json.loads(run(CLI, "trace", "timeline", "jobs.ktr", "--json").stdout)
    assert page["nested"] == 2 and page["errors"] == 2
    limited = run(app, "--replay", "jobs.ktr", "--step", "--until", "2", data=b"\n\n")
    assert b"event 2 task.item at line 7:" in limited.stderr and not limited.stdout
    original = Path("jobs.ktr").read_bytes()
    changed = original.replace(b"313a61", b"313a63", 1)  # worker argument 1:a
    assert changed != original
    Path("jobs.ktr").write_bytes(changed)
    mismatch = run(app, "--replay", "jobs.ktr", "--until", "2", fail=True)
    assert b"arguments changed" in mismatch.stderr and b"line 4:" in mismatch.stderr


if __name__ == "__main__":
    start = Path.cwd()
    with tempfile.TemporaryDirectory(prefix="krygo replay ") as tmp:
        try:
            os.chdir(tmp)
            reports()
            controls()
            workers()
        finally:
            os.chdir(start)
    print("Redacted reports, worker validation and controlled Rust and C11 replay passed")
    import dev14
    dev14.exercise()
