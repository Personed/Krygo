"""Compare C11 and Rust output on a deterministic set of UTF-8 inputs."""
import os
from pathlib import Path
import random
import subprocess
from tempfile import TemporaryDirectory

EXT = ".exe" if os.name == "nt" else ""
CLI = Path(__file__).resolve().parents[1] / "target/release" / ("krygo" + EXT)
RANDOM_CASES = 4000
OUTPUTS = 15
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
        print(len(trim(text::join(["　", row, "🏁", ""], " → "))))
        print(len(trim(text::join([row, "", "東京"], sep))))
        print(text::contains(row, sep))
        print(text::join(pieces, to))
        let changed = text::replace(row, sep, to)
        print(changed)
        print(len(changed))
        print(len(text::replace(row, " ", "_")))
        print(row)
        print(text::upper(row))
        print(text::lower(row))
        print(pieces[1].unwrap_or("missing"))
        print(parse_int(row).unwrap_or(-1))
        print("«{row}» {i}")
    }
    let pages = parse_int(input()).unwrap_or(0)
    for i in 0..pages {
        let page = input()
        print(text::upper(page))
        print(text::lower(page))
    }
}
'''


def inputs():
    rng = random.Random(13)
    # Include combining marks, expanding case mappings, NUL and four-byte
    # scalars. Avoid contextual case rules such as Greek final sigma.
    alphabet = "abCD193.,\t ǅİßĀαζáãƒक\0漢🚗🫧➜\u0301\u2003\u3000"
    # Reuse identical byte sizes with different scalar counts. Exercise
    # case conversion and replacement just below, at and above stack capacity.
    edges = [("abcD", "D", "☕"), ("🚗", "🚗", "車"), ("éß", "ß", "")]
    edges.extend([(" x João🚗 李  ", " ", "_"), ("a\0東\0🫧", "\0", "a"),
                  ("x🚗xx", "x", "\0"), ("xy🚗xy", "xy", "é"),
                  ("é🫧é", "é", "ab"), ("x" * 511 + "李", "x", "y")])
    for width in (127, 128, 129, 511, 512, 513):
        edges.extend([("A" * width, "A", "é"), ("İ" * width, "İ", "b"),
                      ("x" * (width - 3) + "ßa", "x", "ab")])
    # Exercise both sides of the split boundary cache and strict signed
    # integer parsing, including embedded zeroes and many leading zeroes.
    edges.extend([("🚗".join(["x"] * n), "🚗", ".") for n in (7, 8, 9, 10, 40)])
    edges.extend((row, ",", "|") for row in (
        "0", "-0", "+", "-", "0" * 100 + "71", "+9223372036854775807",
        "9223372036854775808", "-9223372036854775808", "-9223372036854775809",
        "18446744073709551616", "9" * 100, "42\0", "１２", " 3", "3 "))
    cases = RANDOM_CASES + len(edges)
    lines = [str(cases)]
    for row in edges:
        lines.extend(row)
    for _ in range(RANDOM_CASES):
        size = rng.choice([0, 1, 4, 7, 21, 63, 128, 255, 256, 257, 384])
        row = "".join(rng.choices(alphabet, k=size))
        sep = rng.choice(["", "ab", "a", "ß", "🚗", "\0", "漢", "ΑΑ", "✨", row[:rng.randrange(7)]])
        replacement = rng.choice(["", "OK", "☕é", "\0", "🫧"])
        lines.extend([row, sep, replacement])
    # Exercise every valid non-ASCII scalar, including the gaps in strided
    # ranges. Spaces isolate each character from contextual case rules.
    pages = []
    for first in range(0, 0x110000, 4096):
        pages.append(" ".join(chr(c) for c in range(max(128, first), first + 4096)
                              if not 0xD800 <= c <= 0xDFFF))
    lines.extend([str(len(pages)), *pages])
    return ("\n".join(lines) + "\n").encode("utf-8"), len(pages), cases


def exercise(root):
    source = root / "text.kg"
    source.write_text(PROGRAM, encoding="utf-8")
    data, pages, cases = inputs()

    def run(target):
        binary = root / (target + EXT)
        subprocess.run([CLI, "build", source, "--target", target, "-o", binary],
                       check=True, timeout=120)
        return subprocess.check_output([binary], input=data, timeout=90)

    expected = run("rust")
    actual = run("host")
    assert expected.count(b"\n") == cases * OUTPUTS + pages * 2
    if actual != expected:
        for i, (a, b) in enumerate(zip(actual.split(b"\n"), expected.split(b"\n"))):
            if a != b:
                if i >= cases * OUTPUTS:
                    page, direction = divmod(i - cases * OUTPUTS, 2)
                    raise AssertionError(f"Unicode page {page}, conversion {direction} differs")
                raise AssertionError(f"case {i // OUTPUTS}, output {i % OUTPUTS}: {a!r} != {b!r}")
        raise AssertionError("different output lengths")
    print(f"Host matched Rust for {cases} UTF-8 cases and {cases * OUTPUTS} outputs")
    print("Uppercase and lowercase matched Rust on every isolated non-ASCII scalar")


if __name__ == "__main__":
    with TemporaryDirectory() as folder:
        exercise(Path(folder))
