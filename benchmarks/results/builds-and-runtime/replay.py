"""Cross-check the two versions' recording and playback on all three release platforms."""
from argparse import ArgumentParser
from hashlib import sha256
from pathlib import Path
import os
from subprocess import run
from tempfile import TemporaryDirectory

PROGRAM = """import std::text
fn main() uses Console {
    var xs = ["one", "dois"]
    let saved = xs
    for i in 0..4096 {
        let row = input()
        xs = set(xs, i%2, text::upper(row)).unwrap_or(xs)
        print(text::join(xs, "→"))
    }
    assert_eq(saved, ["one", "dois"])
}"""


def verify(root, baseline, candidate):
    def executable(name):
        return root / (name + (".exe" if os.name == "nt" else ""))

    def call(*args, stdin=b"", ok=True):
        proc = run(args, input=stdin, cwd=root, capture_output=True, timeout=30)
        assert proc.returncode == (0 if ok else 1), (args, proc.returncode, proc.stderr[:150])
        return proc

    source = root / "main.kg"
    source.write_text(PROGRAM, encoding="utf-8")
    data = "".join(f"corrida {i} — São Paulo\t👨🏽‍🚀\0ßK 東京\r\n" for i in range(4096)).encode()
    logs = []
    outputs = []
    for name, compiler in [("base", baseline), ("candidate", candidate)]:
        app = executable(name)
        call(compiler.resolve(), "build", source, "-o", app)
        trace = root / (name + ".ktr")
        original = call(app, "--record", trace, stdin=data)
        plain = call(app, stdin=data)
        assert original.stdout == plain.stdout
        logs.append(trace.read_bytes())
        outputs.append(plain.stdout)
        assert b"expected --allow-net" in call(app, "--allow-net", "invalid", ok=False).stderr
        assert b"invalid directory" in call(app, "--allow-read", "missing", ok=False).stderr
        assert b"TLS requires" in call(app, "--tls-key", "missing", ok=False).stderr
    assert outputs[0] == outputs[1] and logs[0] == logs[1]
    for name, other in [("base", "candidate"), ("candidate", "base")]:
        replay = call(executable(name), "--replay", root / (other + ".ktr"))
        assert replay.stdout == outputs[0] and b"8192 events" in replay.stderr

    log = logs[0]
    invalid = [log[:-22], log + b"\n"]
    for prefix in (b"0", b"fe", b"XX"):
        invalid.append(log.replace(b"in\t", b"in\t" + prefix, 1))
    bad = root / "bad.ktr"
    for malformed in invalid:
        bad.write_bytes(malformed)
        old = call(executable("base"), "--replay", bad, ok=False)
        new = call(executable("candidate"), "--replay", bad, ok=False)
        assert (old.stdout, old.stderr) == (new.stdout, new.stderr)
    print("Matched 8,192 events in both directions and five rejected logs.", sha256(log).hexdigest())


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("Verification needs assertions enabled")
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("candidate", type=Path)
    args = parser.parse_args()
    with TemporaryDirectory() as folder:
        verify(Path(folder), args.baseline, args.candidate)
