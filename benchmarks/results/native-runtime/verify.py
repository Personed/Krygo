"""Verify the native execution archive and reproduce its comparison tables."""
import hashlib
import json
from pathlib import Path
from statistics import geometric_mean, median
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1]))
import compare_host
import run

BASE = "2431e67637dbda441871bdc6407976b414a823af"
SOURCE = "a1c4b4ef64730d683c1d7240058ed34eb89d3d63"
MERGE = "72f3e04bcc88b18b88f43674223510601f3945ef"
SYSTEMS = {
    "windows": ("Windows", "Windows x86-64"),
    "macos": ("Darwin", "macOS ARM64"),
    "linux": ("Linux", "Linux x86-64"),
    "local": ("Linux", "Linux VM"),
}


def read(folder, revision, system, render):
    data = json.loads((folder / "samples.json").read_text(encoding="utf-8"))
    env = data["environment"]
    assert (env["revision"], env["system"]) == (revision, system), folder
    assert env["laps_sha256"] == hashlib.sha256(run.lap_data()).hexdigest()
    assert render(data) == (folder / "summary.md").read_text(encoding="utf-8"), folder
    return data


def samples(row, builds, runs, linux):
    assert (len(row["build_ns"]), len(row["run_ns"])) == (builds, runs)
    assert all(type(v) is int and v > 0 for v in row["build_ns"] + row["run_ns"])
    assert len(row["peak_kib"]) == (runs if linux else 0)
    assert all(type(v) is int and v >= 0 for v in row["peak_kib"])
    if builds:
        assert row["bytes"] > 0


def paired(folder, system, target):
    path = HERE / folder
    if target == "native":
        path /= "native"
    local = folder == "local"
    data = read(path, SOURCE if local else MERGE, system, compare_host.table)
    assert (data["baseline"], data["target"]) == (BASE, target)
    assert data["linux_stats"] == (system == "Linux" and target == "host")
    builds, runs = (12, 60) if local else (6, 20)
    assert (data["build_samples"], data["samples"]) == (builds, runs)
    expected = compare_host.NATIVE_CASES if target == "native" else compare_host.WORKLOADS
    assert [(r["workload"], r["expected"]) for r in data["rows"]] == list(expected.items())
    for row in data["rows"]:
        for item in (row["before"], row["after"]):
            samples(item, builds, runs, system == "Linux")
            if data["linux_stats"]:
                assert item["cached"] == item["live_bytes"] == 0
                assert item["peak_bytes"] <= item["reserved_peak"] <= item["peak_bytes"] + 131072
    return data


def suite():
    data = read(HERE / "ci-suite", MERGE, "Linux", run.table)
    names = {(case, "Krygo " + t) for case in run.CASES for t in run.targets(case)}
    names.update((case, lang) for case in run.CASES
                 for lang in ("C++", "Go", "Python", "Rust", "Kotlin/JVM"))
    assert len(data["rows"]) == len(names) == 34 and data["samples"] == 9
    assert {(r["workload"], r["name"]) for r in data["rows"]} == names
    for row in data["rows"]:
        assert row["expected"] == run.CASES[row["workload"]]
        samples(row, 0 if row["name"] == "Python" else 3, 9, True)


def ratio(row, key):
    def value(label):
        x = row[label][key]
        return x if key == "bytes" else median(x)
    return value("after") / value("before")


def tables():
    means = ["| Runner | Build time | File size | Process time |",
             "| --- | ---: | ---: | ---: |"]
    cases = ["| Runner | Program | Before (ms) | After (ms) | Change | Speedup |",
             "| --- | --- | ---: | ---: | ---: | ---: |"]
    for folder, (system, label) in SYSTEMS.items():
        native = paired(folder, system, "native")
        host = paired(folder, system, "host")
        assert native["environment"] == host["environment"]
        rows = native["rows"]
        changes = [geometric_mean(ratio(r, k) for r in rows) - 1
                   for k in ("build_ns", "bytes", "run_ns")]
        means.append(f"| [{label}]({folder}/native/summary.md) | " +
                     " | ".join(f"{x:+.1%}" for x in changes) + " |")
        for row in rows:
            a, b = (median(row[k]["run_ns"]) / 1e6 for k in ("before", "after"))
            cases.append(f"| {label} | {row['workload']} | {a:.3f} | {b:.3f} | "
                         f"{b/a-1:+.1%} | {a/b:.2f}× |")
    return "\n".join(means), "\n".join(cases)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("Run without -O to enable verification")
    suite()
    overview = (HERE / "README.md").read_text(encoding="utf-8")
    for table in tables():
        assert table in overview
        print(table, end="\n\n")
    print("Verified eight paired reports and 34 Linux language configurations.")
