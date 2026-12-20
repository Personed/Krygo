"""Compare incremental and fresh JSON diagnostics on a reproducible edit stream."""
import argparse
from collections import Counter
import json
from pathlib import Path
from random import Random
import subprocess
from tempfile import TemporaryDirectory

FILES = {
    "main.kg": "import points import venues fn main() uses Console {print(points::total())}",
    "points.kg": "import score pub fn total()->Int { return score::bonus(4) }",
    "score.kg": ('pub fn bonus(n: Int)->Int {return n+1}\nfn aux()->Bool {return true}\n'
                 'test "double" {assert_eq(bonus(1),2)}'),
    "venues.kg": "pub fn id()->Int {return 1}",
}
EDITS = [
    ("score.kg", "return n+1", [
        "return n+117", "return false", "return n", "return n// hi\n", "return missing",
        'return n+"x"', "return n+1} fn other() {", "return n+1}fn aux(){",
        "// noop\nreturn -n", "return n-2", "return n+1 // 😀\n",
    ]),
    ("score.kg", "pub fn bonus", ["fn bonus", "pub fn newName"]),
    ("score.kg", "Int)->Int", ["Bool)->Int", "Int)->Bool", "Int)->Int uses Clock"]),
    ("points.kg", "score::bonus(4)", [
        "score::bonus(7)", "score::bonus(true)", "score::bonus()", "score::newName(2)",
    ]),
    ("main.kg", "uses Console", ["", "uses Console, Clock"]),
    ("score.kg", "bonus(1),2", ["bonus(3),4", "bonus(3),true", "bonus(1),12"]),
    ("venues.kg", "return 1", ["return false", "return 42", "return 0"]),
]


def check(binary, root, *flags):
    run = subprocess.run([binary, "check", "--json", *flags], cwd=root,
                         capture_output=True, timeout=10)
    if run.returncode not in (0, 1):
        raise RuntimeError((run.returncode, run.stderr))
    data = json.loads(run.stdout)
    if (run.returncode == 0) != data["ok"]:
        raise ValueError((run.returncode, data))
    return data


def exercise(baseline, candidate):
    rng = Random(110)
    counts = Counter()
    with TemporaryDirectory() as tmp:
        root = Path(tmp)
        for i in range(400):
            # Reset every fourth state, keeping the prior incremental cache.
            files = FILES.copy()
            if i % 4:
                for _ in range(rng.randint(1, 3)):
                    name, old, choices = rng.choice(EDITS)
                    files[name] = files[name].replace(old, rng.choice(choices), 1)
            for name, source in files.items():
                (root / name).write_bytes(source.encode())
            full = check(candidate, root)
            edited = check(candidate, root, "--incremental", "cache")
            again = check(candidate, root, "--incremental", "cache")
            previous = check(baseline, root)
            if not (full == edited == again == previous):
                raise ValueError((i, files, full, edited, again, previous))
            counts[full.get("code", "ok")] += 1
    if not 0 < counts["ok"] < 400:
        raise ValueError("Expected successful and failing checks")
    return counts


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("candidate", type=Path)
    args = parser.parse_args()
    print(json.dumps(exercise(args.baseline.resolve(), args.candidate.resolve()), sort_keys=True))
