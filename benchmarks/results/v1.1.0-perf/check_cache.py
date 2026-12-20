"""Compare multi-body edits, unresolved names and recovery with fresh v1.0.2 checks."""
import argparse
from collections import Counter
import json
from pathlib import Path
from random import Random
import sys
from tempfile import TemporaryDirectory

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "v1.1.0"))
from check_edits import check


def exercise(base, candidate):
    rng = Random(11016)
    results = Counter()
    with TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / "other.kg").write_bytes(b"pub fn f000(n:Int)->Int{return n} fn hidden()->Int{return 2}")
        for n in [1, 5, 6, 7, 16, 63, 64, 65, 96, 127, 130, 255, 256, 289]:
            for turn in range(64):
                names = [f"f{i:03}" for i in range(n)]
                bodies = ["return n+1"] * n
                call = f"scores::{rng.choice(names)}(2)"
                if turn % 4:
                    for i in rng.sample(range(n), rng.randint(1, min(n, 6))):
                        bodies[i] = rng.choice([
                            "return n+9", "return n", "return n*20", "return n+1 // }\n",
                            "if true {return n} return 0", "// { 😃\r\nreturn n+2",
                            "return n + false", "return false", "return n+(1",
                            "return n} fn a()->Int{return n", "print(n) return n",
                            "return n + f000(2)", "return f000(false)",
                        ])
                    if turn % 3 == 0:
                        call = rng.choice(["other::f000(3)", "f000(5)", "other::hidden()",
                                           "scores::f000(true)", "other::absent()"])
                leaf = "".join(f"pub fn {name}(n:Int)->Int{{{body}}}\n" for name, body in zip(names, bodies))
                entry = f"import scores import other fn main() uses Console {{print({call})}}"
                (root / "main.kg").write_bytes(entry.encode())
                (root / "scores.kg").write_bytes(leaf.encode())
                expected = check(base, root)
                actual = check(candidate, root)
                cached = check(candidate, root, "--incremental", "cache")
                repeated = check(candidate, root, "--incremental", "cache")
                if not expected == actual == cached == repeated:
                    raise ValueError((n, turn, entry, expected, actual, cached, repeated))
                results[expected.get("code", "ok")] += 1
    if not 0 < results["ok"] < sum(results.values()):
        raise ValueError("Expected passing and failing checks")
    return results


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("candidate", type=Path)
    args = parser.parse_args()
    print(json.dumps(exercise(args.baseline.resolve(), args.candidate.resolve()), sort_keys=True))
