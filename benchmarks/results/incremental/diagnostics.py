"""Compare full 0.9.0 diagnostics and cached candidate diagnostics after edits."""
import argparse
from collections import Counter
import json
from pathlib import Path
from random import Random
import subprocess
from tempfile import TemporaryDirectory

SOURCES = {
    "main.kg": 'import cup import b\nfn main() uses Console { print("José 🏁") print(cup::val() + b::val()) }\n',
    "cup.kg": 'import a\npub fn val()->Int{ return a::score(3) }\ntest "cup" { assert_eq(val(),4) }\n',
    "a.kg": "// ação\r\npub fn score(n:Int)->Int{ if n<0 { return 0 } return n + 1 }\r\n",
    "b.kg": "pub fn val()->Int{ return 10 }\nfn helper()->Int{ return val() }\n",
}


def edits():
    rng = Random(901)
    for i in range(600):
        key = rng.choice(list(SOURCES))
        text = SOURCES[key]
        if i % 5 == 0:
            text = (text.replace("return 10", f"return {i}").replace("José", f"Óleo {i}")
                    .replace("score(3)", f"score({i})").replace("n + 1", f"n + {i}"))
        else:
            first = rng.randrange(len(text))
            end = first + rng.randrange(4)
            insert = rng.choice(["{", "}", "// 🏁\n", "x", "", " ", "true", "42", "(", ")", "🦀", "::", '"', "import cup\n"])
            text = text[:first] + insert + text[end:]
        yield key, text


def check(root, cli, *options):
    result = subprocess.run([cli, "check", "--json", *options], cwd=root, capture_output=True, timeout=10)
    if result.returncode not in (0, 1):
        raise ValueError(result)
    return result.returncode, json.loads(result.stdout)


def compare(base, candidate):
    counts = Counter()
    with TemporaryDirectory() as temp:
        root = Path(temp)
        for key, source in SOURCES.items():
            (root / key).write_bytes(source.encode())
        incremental = ("--incremental", "cache")
        if not check(root, candidate, *incremental) == check(root, base) == (0, {"ok": True}):
            raise ValueError("Invalid fixture")
        for i, (key, text) in enumerate(edits()):
            (root / key).write_bytes(text.encode())
            before = check(root, base)
            after = check(root, candidate, *incremental)
            if before != after:
                raise ValueError((i, key, text, before, after))
            counts[before[0]] += 1
            (root / key).write_bytes(SOURCES[key].encode())
    print(f"{counts.total()} matching results, {counts[0]} successes and {counts[1]} errors.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline_cli", type=Path)
    parser.add_argument("candidate_cli", type=Path)
    args = parser.parse_args()
    compare(args.baseline_cli.resolve(), args.candidate_cli.resolve())
