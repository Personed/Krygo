"""Compare C11 and Rust output on a deterministic set of UTF-8 inputs."""
import os
from pathlib import Path
import random
import subprocess
from tempfile import TemporaryDirectory

EXT = ".exe" if os.name == "nt" else ""
CLI = Path(__file__).resolve().parents[1] / "target/release" / ("krygo" + EXT)
CASES = 4000
PROGRAM = r'''
import std::text

fn main() uses Console {
    let count = parse_int(input()).unwrap_or(0)
    for i in 0..count {
        let row = input()
        let sep = input()
        let to = input()
        let pieces = split(row, sep)
        print(len(row))
        print(trim(row))
        print(text::contains(row, sep))
        print(text::join(pieces, to))
        print(text::replace(row, sep, to))
        print(text::upper(row))
        print(text::lower(row))
        print(pieces[1].unwrap_or("missing"))
        print(parse_int(row).unwrap_or(-1))
        print("«{row}» {i}")
    }
}
'''


def inputs():
    rng = random.Random(13)
    # Include combining marks, expanding case mappings, NUL and four-byte
    # scalars. Avoid contextual case rules such as Greek final sigma.
    alphabet = "abCD193.,\t ǅİßĀαζáãƒक\0漢🚗🫧➜\u0301\u2003\u3000"
    lines = [str(CASES)]
    for _ in range(CASES):
        size = rng.choice([0, 1, 4, 7, 21, 63, 128, 255, 256, 257, 384])
        row = "".join(rng.choices(alphabet, k=size))
        sep = rng.choice(["", "ab", "a", "ß", "🚗", "\0", "漢", "ΑΑ", "✨", row[:rng.randrange(7)]])
        replacement = rng.choice(["", "OK", "☕é", "\0", "🫧"])
        lines.extend([row, sep, replacement])
    return ("\n".join(lines) + "\n").encode("utf-8")


def exercise(root):
    source = root / "text.kg"
    source.write_text(PROGRAM, encoding="utf-8")
    data = inputs()

    def run(target):
        binary = root / (target + EXT)
        subprocess.run([CLI, "build", source, "--target", target, "-o", binary],
                       check=True, timeout=120)
        return subprocess.check_output([binary], input=data, timeout=90)

    expected = run("rust")
    actual = run("host")
    assert expected.count(b"\n") == CASES * 10
    if actual != expected:
        for i, (a, b) in enumerate(zip(actual.split(b"\n"), expected.split(b"\n"))):
            if a != b:
                raise AssertionError(f"case {i // 10}, output {i % 10}: {a!r} != {b!r}")
        raise AssertionError("different output lengths")
    print(f"Host matched Rust for {CASES} UTF-8 cases and {CASES * 10} outputs")


if __name__ == "__main__":
    with TemporaryDirectory() as folder:
        exercise(Path(folder))
