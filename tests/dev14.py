"""Public command smoke tests shared by all release hosts."""
import json
import os
from pathlib import Path
import subprocess
import tempfile

from direct import LOCAL, ROOT
from replay13 import CLI, EXT, run


def targets():
    source = ROOT / "tests" / "float14.kg"
    for target in ("elf", "pe", "macho", "wasm"):
        image = Path("calc-" + target + EXT).resolve()
        output = run(CLI, "build", source, "--target", target, "--explain-target", "-o", image)
        assert b"no external compiler" in output.stderr
        assert image.stat().st_size
        if target == LOCAL:
            assert run(image).stdout.strip() == b"float ok"
    for target in ("wasm", "native", "rust"):
        assert run(CLI, "run", source, "--target", target).stdout.strip() == b"float ok"
    Path("format.kg").write_text('fn main() uses Console {print(2.5)}', encoding="utf8")
    report = run(CLI, "build", "format.kg", "--target", "native", "--explain-target", "-o", "fmt" + EXT)
    if LOCAL:
        assert b"C11 fallback" in report.stderr and b"E101" in report.stderr, report.stderr


def commands():
    doctor = json.loads(run(CLI, "doctor", "--json").stdout)
    assert "rustc" in doctor["tools"] and "direct" in doctor
    Path("warn.kg").write_text("fn main(){ var n=1 if true {assert(n==1)} }", encoding="utf8")
    warnings = json.loads(run(CLI, "lint", "warn.kg", "--json", fail=True).stdout)
    assert [d["code"] for d in warnings] == ["L001", "L003"], warnings
    assert b"checked 1 bodies" in run(CLI, "watch", "warn.kg", "--once").stdout

    source = Path("lib.kg")
    source.write_text("pub fn add(n:Int)->Int {return n+2}\nfn id(a:Float)->Float{return a}", encoding="utf8")
    server = [CLI, "check-server", source, "--incremental", "cache"]
    def check():
        return json.loads(run(*server, data=b"wasm\n").stdout)
    fresh = check()
    assert fresh["ok"] and fresh["bodies"] == 2, fresh
    warm = check()
    assert warm["bodies"] == 0 and fresh["wasm"] == warm["wasm"], warm
    source.write_text(source.read_text().replace("n+2", "n+3"), encoding="utf8")
    changed = check()
    assert changed["bodies"] == 1 and changed["wasm"] != warm["wasm"], changed
    for entry in Path("cache").rglob("*.kgc"):
        entry.write_bytes(b"broken")
    assert check()["bodies"] == 2
    source.write_text('pub fn add(n:Int)->Int {return "x"}', encoding="utf8")
    assert not check()["ok"]

    # Two independent edits in one request are validated together.
    Path("app.kg").write_text("import a import b fn sum()->Int{return a::v()+b::v()}", encoding="utf8")
    def edit(n):
        for file in ("a.kg", "b.kg"):
            Path(file).write_text("pub fn v()->Int{return " + n + "}", encoding="utf8")
    edit("1")
    with subprocess.Popen([CLI, "check-server", "app.kg"], stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE) as proc:
        def request():
            proc.stdin.write(b"check\n")
            proc.stdin.flush()
            return json.loads(proc.stdout.readline())
        try:
            assert request()["bodies"] == 3
            edit("2")
            assert request()["bodies"] == 2
            edit("3")
            Path("b.kg").write_text('pub fn v()->Int{return "bad"}', encoding="utf8")
            assert not request()["ok"]
            edit("2")
            assert request()["reused"]
        finally:
            proc.stdin.close()
            proc.wait(timeout=30)


def debug():
    source = Path("game.kg")
    source.write_text('''fn show(s:String) uses Console {
    print(s)
}
fn main() uses Console {
    let name = input()
    show(name)
}
test "check" {
    assert(true)
}
''', encoding="utf8")
    run(CLI, "run", source, "--record", "session.ktr", data="João\n".encode())
    run(CLI, "trace", "checkpoint", "session.ktr", "--at", "2", "-o", "session.pos")
    replay = [CLI, "replay", source, "session.ktr", "--debug"]
    state = run(*replay, "--resume", "session.pos", data=b"stack\nlocals 1\nc\n").stderr
    assert b"#0 show" in state and b"#1 main" in state and 'name = "João"'.encode() in state, state
    assert b"replay verified (2 events)" in state
    state = run(*replay, "--protocol", "--break-at", "2", data=b"c\n").stderr
    assert b"@stop\t2\tout" in state and b"@local\t0\ts\t" in state, state
    raw = Path("session.ktr").read_bytes()
    Path("other.ktr").write_bytes(raw.replace(b"out\t", b"out\t31"))
    assert b"event 2 out" in run(*replay, "--diff", "other.ktr", data=b"c\n").stderr
    run(CLI, "replay", source, "other.ktr", "--resume", "session.pos", fail=True)
    run(*replay, "--diff", "session.ktr", fail=True)
    broken = b"krygo-trace 1\n" + b"out\t78\n" * 11000 + b"out\tzz\nend\t\n"
    Path("bad.ktr").write_bytes(broken)
    assert b"11001" in run(CLI, "trace", "verify", "bad.ktr", fail=True).stderr
    run(CLI, "test", source, "--coverage", "lines.lcov")
    report = Path("lines.lcov").read_text(encoding="utf8")
    assert "DA:9,1" in report and "DA:2,0" in report and "end_of_record" in report, report


def exercise():
    start = Path.cwd()
    with tempfile.TemporaryDirectory(prefix="krygo 14 ") as tmp:
        try:
            os.chdir(tmp)
            targets()
            commands()
            debug()
        finally:
            os.chdir(start)
    print("Direct floats, persistent IR, development commands, LCOV and replay debugger passed")


if __name__ == "__main__":
    exercise()
