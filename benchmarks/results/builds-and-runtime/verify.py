"""Validate the archived paired measurements and recalculate the overview."""
import hashlib
import json
from pathlib import Path
from statistics import median
from tempfile import TemporaryDirectory
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1]))
import compare_host as host
import compare_tools
import run

BASE = "792a9e78fd7f30dac2adc9d5f3a9f30515eb2d40"
CANDIDATE = "bb15542136bef22b1ad8c91c83d2314a51d6ab30"
PLATFORMS = {"linux": ("Linux", "Linux x86-64"), "windows": ("Windows", "Windows x86-64"),
             "macos": ("Darwin", "macOS ARM64")}
BACKENDS = {"rust": "Rust", "host": "C11", "native": "Native"}
LABELS = ("before", "after")


def numbers(items, size):
    assert len(items) == size and all(type(x) is int and x > 0 for x in items)


def read(folder, system, target):
    data = json.loads((folder / "samples.json").read_text(encoding="utf-8"))
    env = data["environment"]
    assert (env["system"], env["revision"], data["baseline"]) == (system, CANDIDATE, BASE)
    assert env["laps_sha256"] == hashlib.sha256(run.lap_data()).hexdigest()
    assert data["target"] == target
    assert (data["build_samples"], data["samples"]) == (6, 20)
    render = compare_tools.table if target == "tools" else host.table
    assert render(data) == (folder / "summary.md").read_text(encoding="utf-8")
    if target == "tools":
        assert data["paired_checks"] and (data["packages"], data["helpers_per_package"]) == (24, 96)
        assert tuple(r["workload"] for r in data["rows"]) == compare_tools.EDIT_CASES
        for row in data["rows"]:
            for label in LABELS:
                numbers(row[label], 20)
        return data
    cases = host.NATIVE_CASES if target == "native" else host.WORKLOADS
    assert [(r["workload"], r["expected"]) for r in data["rows"]] == list(cases.items())
    assert data["linux_stats"] == (system == "Linux" and target == "host")
    for row in data["rows"]:
        for label in LABELS:
            item = row[label]
            numbers(item["build_ns"], 6)
            numbers(item["run_ns"], 20)
            assert item["bytes"] > 0
            assert len(item["peak_kib"]) == (20 if system == "Linux" else 0)
            assert all(type(k) is int and k >= 0 for k in item["peak_kib"])
            if data["linux_stats"]:
                assert item["cached"] == item["live_bytes"] == 0
                assert item["peak_bytes"] <= item["reserved_peak"] <= item["peak_bytes"] + 131072
    return data


def change(row, key):
    before, after = (median(row[label][key]) for label in LABELS)
    return after / before - 1


def percentage(value):
    return "0.0%" if abs(value) < 0.0005 else f"{value:+.1%}"


def overview():
    table = ["| Runner | Backend | Programs | Build time | Process time |",
             "| --- | --- | ---: | ---: | ---: |"]
    with TemporaryDirectory() as temp:
        digest = compare_tools.fixture(Path(temp) / "league")
    for name, (system, label) in PLATFORMS.items():
        controls = read(HERE / name / "tools", system, "tools")
        assert controls["fixture_sha256"] == digest
        assert controls["cache_bytes"] == {"before": 9083, "after": 9083}
        for target, title in BACKENDS.items():
            data = read(HERE / name / target, system, target)
            for key in ("environment", "compiler_bytes", "rustc", "cc", "python"):
                assert data[key] == controls[key]
            rows = data["rows"]
            changes = [median(change(row, metric) for row in rows)
                       for metric in ("build_ns", "run_ns")]
            table.append(f"| {label} | [{title}]({name}/{target}/summary.md) | {len(rows)} | "
                         f"{percentage(changes[0])} | {percentage(changes[1])} |")
    return "\n".join(table)


def cases():
    table = ["| Program | Linux x86-64 | Windows x86-64 | macOS ARM64 |",
             "| --- | ---: | ---: | ---: |"]
    groups = [read(HERE / name / "rust", system, "rust")["rows"]
              for name, (system, _) in PLATFORMS.items()]
    for rows in zip(*groups):
        cells = []
        for row in rows:
            old, new = (median(row[label]["run_ns"]) / 1e6 for label in LABELS)
            cells.append(f"{old:.3f} → {new:.3f} ({percentage(new / old - 1)})")
        table.append(f"| `{rows[0]['workload']}` | " + " | ".join(cells) + " |")
    return "\n".join(table)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("Verification needs assertions enabled")
    table = overview()
    report = (HERE / "README.md").read_text(encoding="utf-8")
    assert table in report and cases() in report
    print(table)
    print("Verified 72 program comparisons, 33 tooling comparisons and 12 reports.")
