"""Recalculate the archived 0.8 reports with the runner from this checkout."""
import hashlib
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1]))
import compare_host
import run

BASE = "8242478fa9b6394a9df9ea594d12e352fb3185bf"
FIRST = "1003163a74ffe7251060f540dcaefecea906b76b"
MERGE = "8227553625314ed1c688273b020b76421855ddcc"
LOCAL = ("42ff6c336aa3281dceb100081fc834e57d224cbc", "2080dcdd0edc5120f0a7c18d4433ac676ba8d0aa",
         "d25ba627af77706d27b144d5dbadb778f854d0aa")


def verify(path, target, rev, before=None):
    raw = json.loads((path / "samples.json").read_text(encoding="utf-8"))
    env = raw["environment"]
    assert env["revision"] == rev
    assert env["laps_sha256"] == hashlib.sha256(run.lap_data()).hexdigest()
    report = (path / "summary.md").read_text(encoding="utf-8")
    if target:
        assert raw["target"] == target and raw["baseline"] == before
        assert (raw["build_samples"], raw["samples"]) == ((12, 60) if before == LOCAL[0] else (6, 20))
        assert report == compare_host.table(raw)
        expected = compare_host.WORKLOADS if target == "host" else compare_host.NATIVE_CASES
        assert [r["workload"] for r in raw["rows"]] == list(expected)
    else:
        assert report == run.table(raw)
        expected = run.CASES
        names = {(case, "Krygo " + t) for case in expected for t in run.targets(case)}
        names.update((case, lang) for case in expected
                     for lang in ["C++", "Go", "Python", "Rust", "Kotlin/JVM"])
        assert len(raw["rows"]) == len(names) == 34
        assert {(r["workload"], r["name"]) for r in raw["rows"]} == names
    builds = runs = 0
    for row in raw["rows"]:
        assert row["expected"] == expected[row["workload"]]
        for item in ([row["before"], row["after"]] if target else [row]):
            assert len(item["run_ns"]) == raw["samples"]
            assert len(item["build_ns"]) == (0 if row.get("name") == "Python"
                                             else raw.get("build_samples", 3))
            assert all(type(x) is int and x > 0 for x in item["run_ns"] + item["build_ns"])
            assert len(item["peak_kib"]) == (raw["samples"] if env["system"] == "Linux" else 0)
            assert all(x >= 0 for x in item["peak_kib"])
            if raw.get("linux_stats"):
                assert item["live_bytes"] == item["cached"] == 0
                assert item["peak_bytes"] <= item["reserved_peak"] <= item["peak_bytes"] + 131072
            builds += len(item["build_ns"])
            runs += len(item["run_ns"])
    return builds, runs


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("Run without -O to check assertions")
    verify(HERE / "baseline", None, BASE)
    for root, merge, candidate in [(HERE / "pre-tuning", FIRST, LOCAL[1]), (HERE, MERGE, LOCAL[2])]:
        verify(root / "ci-suite", None, merge)
        builds = runs = 0
        for folder in ["linux", "windows", "macos", "local"]:
            before, rev = (LOCAL[0], candidate) if folder == "local" else (BASE, merge)
            for subdir, target in [("", "host"), ("native", "native")]:
                b, r = verify(root / folder / subdir, target, rev, before)
                builds += b
                runs += r
        print(f"{root.name} verified {builds} paired build samples and {runs} execution samples.")
    print("Verified 3 × 34 configurations in the full Linux comparisons.")
