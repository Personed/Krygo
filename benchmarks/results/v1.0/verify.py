"""Check the archived 1.0 comparison without recompiling or rerunning programs."""
from pathlib import Path
from statistics import median
from tempfile import TemporaryDirectory
import hashlib
import json
import re
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1]))
import compare_host as host
import compare_tools
import run
import vertice

BASE = "4ad6f62369aa880a8036e6e896b21d0dbb7dc58c"
PREVIOUS = "792a9e78fd7f30dac2adc9d5f3a9f30515eb2d40"
MERGE = "e92498d6ebc7aeb23baa5021c1ada2b91317412f"
SYSTEMS = {"linux": "Linux", "windows": "Windows", "macos": "Darwin"}
TITLES = {"rust": "Rust", "host": "C11", "native": "Native", "vertice": "Vértice"}


def timings(values, count):
    assert len(values) == count and all(type(n) is int and n > 0 for n in values)


def read(platform, kind, fixture=None):
    folder = HERE / platform / kind
    data = json.loads((folder / "samples.json").read_bytes())
    env = data["environment"]
    focus = kind in {"reference", "repeat", "older"}
    assert env["revision"] == MERGE and env["system"] == SYSTEMS[platform]
    assert env["laps_sha256"] == hashlib.sha256(run.lap_data()).hexdigest()
    assert data["baseline"] == (PREVIOUS if kind in {"reference", "older"} else BASE)
    assert (data["build_samples"], data["samples"]) == (6, 60 if focus else 20)
    assert data["target"] == ("rust" if focus or kind == "vertice" else kind)
    render = compare_tools.table if kind == "tools" else host.table
    assert render(data) == (folder / "summary.md").read_text(encoding="utf-8")
    rows = data["rows"]
    if kind == "tools":
        assert data["paired_checks"] and data["fixture_sha256"] == fixture
        assert tuple(r["workload"] for r in rows) == compare_tools.EDIT_CASES
        for row in rows:
            for label in ("before", "after"):
                timings(row[label], 20)
        return data
    cases = host.NATIVE_CASES if kind == "native" else host.WORKLOADS
    if kind == "vertice":
        cases = {"vertice": vertice.TRANSCRIPT}
    if focus:
        cases = {k: host.WORKLOADS[k] for k in ("fib", "map")}
    assert [(r["workload"], r["expected"]) for r in rows] == list(cases.items())
    assert data["linux_stats"] == (platform == "linux" and kind == "host")
    for row in rows:
        for label in ("before", "after"):
            item = row[label]
            timings(item["build_ns"], 6)
            timings(item["run_ns"], data["samples"])
            assert item["bytes"] > 0 and re.fullmatch("[a-f0-9]{64}", item["sha256"])
            assert len(item["peak_kib"]) == (data["samples"] if platform == "linux" else 0)
            assert all(type(n) is int and n >= 0 for n in item["peak_kib"])
            if data["linux_stats"]:
                assert item["cached"] == item["live_bytes"] == 0
                assert item["peak_bytes"] <= item["reserved_peak"] <= item["peak_bytes"] + 131072
    return data


def change(row, key):
    return median(row["after"][key]) / median(row["before"][key]) - 1


def percent(n):
    return "0.0%" if abs(n) < 0.0005 else f"{n:+.1%}"


def overview():
    lines = ["| System | Backend | Programs | Build time | Process time |",
             "| --- | --- | ---: | ---: | ---: |"]
    with TemporaryDirectory() as temp:
        fixture = compare_tools.fixture(Path(temp) / "league")
    for platform, label in zip(SYSTEMS, ("Linux x86-64", "Windows x86-64", "macOS ARM64")):
        tools = read(platform, "tools", fixture)
        for kind, name in TITLES.items():
            report = read(platform, kind)
            for key in ("environment", "rustc", "cc", "python", "compiler_bytes"):
                assert report[key] == tools[key]
            rows = report["rows"]
            build, run_time = [median(change(r, k) for r in rows) for k in ("build_ns", "run_ns")]
            lines.append(f"| {label} | [{name}]({platform}/{kind}/summary.md) | {len(rows)} | "
                         f"{percent(build)} | {percent(run_time)} |")
    return "\n".join(lines)


def regressions():
    lines = ["| Linux CPU | Baseline | Runs per version | Fibonacci (ms) | Map (ms) |",
             "| --- | --- | ---: | ---: | ---: |"]
    for pair in (("rust", "reference"), ("repeat", "older")):
        current, old = (read("linux", kind) for kind in pair)
        assert current["environment"]["cpu"] == old["environment"]["cpu"]
        for kind, d, base in zip(pair, (current, old), ("0.9.2", "0.9.1")):
            rows = {r["workload"]: r for r in d["rows"]}
            values = []
            for key in ("fib", "map"):
                r = rows[key]
                a, b = (median(r[label]["run_ns"]) / 1e6 for label in ("before", "after"))
                values.append(f"{a:.3f} → {b:.3f} ({percent(change(r, 'run_ns'))})")
            lines.append(f"| {d['environment']['cpu']} | [{base}](linux/{kind}/summary.md) | "
                         f"{d['samples']} | " + " | ".join(values) + " |")
    return "\n".join(lines)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("Verification requires assertions")
    text = (HERE / "README.md").read_text(encoding="utf-8")
    for section in (overview(), regressions()):
        assert section in text
        print(section)
    print("Verified 75 main comparisons, 6 additional Linux pairs and 33 CLI comparisons.")
