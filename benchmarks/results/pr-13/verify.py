"""Verify the PR #13 archive and recompute its tables and machine-readable medians."""
import argparse
import csv
import hashlib
import io
import json
from pathlib import Path
from statistics import median
import sys
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1]))
import compare_host as host
import compare_tools as tools
import vertice

BASE = "8effbd07b3a1e4e2b0913b816d2af47060ce81dc"
TEST_MERGE = "d82513da84ac01270cb2a52787cd1ef758836259"
SYSTEMS = {
    "linux": ("Linux", "Linux", "x86_64"),
    "windows": ("Windows", "Windows", "AMD64"),
    "macos": ("macOS", "Darwin", "arm64"),
}
SIDES = ("before", "after")


def check_series(series, count):
    assert len(series) == count and all(type(n) is int and n > 0 for n in series)


def load():
    # suite: (expected workload results, launches and builds per compiler)
    suites = {
        "rust": (host.WORKLOADS, 20, 6),
        "repeat": (host.WORKLOADS, 40, 8),
        "host": (host.WORKLOADS, 20, 6),
        "native": (host.NATIVE_CASES, 20, 6),
        "vertice": ({"vertice": vertice.TRANSCRIPT}, 20, 6),
        "tools": (dict.fromkeys(tools.EDIT_CASES), 20, 6),
        "original": (host.list_answers(4096), 120, 6),
        "large": (host.list_answers(2**21), 40, 6),
        "fib-map": ({k: host.WORKLOADS[k] for k in ("fib", "map")}, 60, 6),
    }
    with TemporaryDirectory() as tmp:
        fixture = tools.fixture(Path(tmp) / "league")
    laps = hashlib.sha256(host.lap_data()).hexdigest()
    result = {}
    for system, (_, os_name, machine) in SYSTEMS.items():
        root = HERE / system
        cli = json.loads((root / "rebuild.json").read_bytes())
        assert (cli["system"], cli["machine"]) == (os_name, machine)
        for side, revision in zip(SIDES, (BASE, TEST_MERGE)):
            assert cli[side]["revision"] == revision
            for key in ("build_ns", "sizes"):
                check_series(cli[side][key], 4)
        result[system] = {"rebuild": {"compiler": cli}}
        for suite, (answers, launches, builds) in suites.items():
            if suite == "fib-map" and system != "linux":
                continue
            path = root / suite
            data = json.loads((path / "samples.json").read_bytes())
            env = data["environment"]
            assert (data["baseline"], env["revision"]) == (BASE, TEST_MERGE), path
            assert env["system"] == os_name and env["laps_sha256"] == laps, path
            assert (data["samples"], data["build_samples"]) == (launches, builds), path
            assert data["target"] == (suite if suite in ("host", "native", "tools") else "rust")
            assert data.get("list_length") == (2**21 if suite == "large" else None)
            for side in SIDES:
                assert set(cli[side]["sizes"]) == {data["compiler_bytes"][side]}, path
            if suite == "tools":
                assert data["paired_checks"] and data["fixture_sha256"] == fixture, path
                assert (data["packages"], data["helpers_per_package"]) == (24, 96), path
            rows = {r["workload"]: r for r in data["rows"]}
            assert len(rows) == len(data["rows"]) and rows.keys() == answers.keys(), path
            for case, row in rows.items():
                assert row.get("expected") == answers[case], (path, case)
                for side in SIDES:
                    item = row[side]
                    if suite == "tools":
                        check_series(item, launches)
                        continue
                    check_series(item["run_ns"], launches)
                    check_series(item["build_ns"], builds)
                    assert item["bytes"] > 0 and len(bytes.fromhex(item["sha256"])) == 32
                    if system == "linux" and suite == "host":
                        assert item["live_bytes"] == item["cached"] == 0
                        assert item["peak_bytes"] <= item["reserved_peak"] <= item["peak_bytes"] + 131072
            table = tools.table if suite == "tools" else host.table
            assert table(data) == (path / "summary.md").read_text(encoding="utf-8"), path
            result[system][suite] = rows
    return result


def values(row, metric):
    for side in SIDES:
        item = row[side] if metric is None else row[side][metric]
        yield item if isinstance(item, list) else [item]


def change(row, metric="run_ns"):
    before, after = map(median, values(row, metric))
    return after / before - 1


def aggregate(rows, metric):
    return median(change(r, metric) for r in rows.values())


def slower(row):
    before, after = values(row, "run_ns")
    return sum(b > a for a, b in zip(before, after))


def times(row, metric="run_ns", scale=1e6):
    a, b = map(median, values(row, metric))
    return f"{a / scale:.3f} → {b / scale:.3f} ({change(row, metric):+.1%})"


def format_value(n, size):
    return str(int(n)) if size else f"{n / 1e6:.7f}"


def comparison(data):
    out = io.StringIO()
    writer = csv.writer(out, lineterminator="\n")
    writer.writerow(["system", "suite", "workload", "metric", "unit", "samples_per_version",
                     "v1.0.1_median", "pr13_median", "change_pct", "v1.0.1_mad", "pr13_mad", "source"])
    for system, suites in data.items():
        for suite, rows in suites.items():
            source = "rebuild.json" if suite == "rebuild" else suite + "/samples.json"
            metrics = {"tools": [None], "rebuild": ["build_ns", "sizes"]}.get(
                suite, ["build_ns", "run_ns", "bytes"])
            for case, row in rows.items():
                for metric in metrics:
                    size = metric in ("bytes", "sizes")
                    samples = list(values(row, metric))
                    medians = list(map(median, samples))
                    mads = [median(abs(x - m) for x in xs) for xs, m in zip(samples, medians)]
                    name = "size" if size else "build" if metric == "build_ns" else "process"
                    base, candidate, mad_a, mad_b = [format_value(n, size) for n in medians + mads]
                    writer.writerow([system, suite, case, name, "bytes" if size else "ms", len(samples[0]),
                                     base, candidate, f"{100 * change(row, metric):.4f}",
                                     mad_a, mad_b, system + "/" + source])
    return out.getvalue()


def tables(data):
    def line(*cells):
        return "| " + " | ".join(map(str, cells)) + " |"

    for system, d in data.items():
        name = SYSTEMS[system][0]
        yield line(name, *(f"{aggregate(d[s], key):+.1%}" for s in ("rust", "repeat")
                           for key in ("build_ns", "run_ns")))
        cli = d["rebuild"]["compiler"]
        a, b = (int(median(cli[k]["sizes"])) for k in SIDES)
        yield line(name, f"{a:,} → {b:,} ({change(cli, 'sizes'):+.1%})",
                   times(cli, "build_ns", 1e9), times(d["tools"]["check"], None),
                   f"{aggregate(d['rust'], 'bytes'):+.2%}")
        project = d["vertice"]["vertice"]
        yield line(name, times(project, "build_ns"), times(project), f"{slower(project)}/20")
        for suite, length in (("original", 4096), ("large", 2097152)):
            yield line(name, f"[{length:,}]({system}/{suite}/summary.md)",
                       *(f"{change(d[suite][case]):+.2%}" for case in ("inspect", "list")),
                       f"{slower(d[suite]['list'])}/{len(d[suite]['list']['before']['run_ns'])}")
        for suite, label in (("host", "C11"), ("native", "Native")):
            rows = d[suite]
            same = sum(r["before"]["sha256"] == r["after"]["sha256"] for r in rows.values())
            yield line(name, f"[{label}]({system}/{suite}/summary.md)", f"{aggregate(rows, 'build_ns'):+.2%}",
                       f"{aggregate(rows, 'run_ns'):+.2%}", f"{same}/{len(rows)}")
    for case in host.WORKLOADS:
        yield line(f"`{case}`", *(f"{change(d['rust'][case]):+.1%} / {change(d['repeat'][case]):+.1%}"
                                  for d in data.values()))


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("Verification requires assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write-csv", action="store_true", help="regenerate comparison.csv and print table rows")
    args = parser.parse_args()
    archive = load()
    path = HERE / "comparison.csv"
    if args.write_csv:
        path.write_bytes(comparison(archive).encode())
    else:
        assert path.read_text(encoding="utf-8") == comparison(archive)
        report = (HERE / "README.md").read_text(encoding="utf-8").splitlines()
        prefixes = ("| Linux |", "| Windows |", "| macOS |", "| `")
        published = [r for r in report if r.startswith(prefixes)]
        assert sorted(published) == sorted(tables(archive)), "Published tables differ from the samples"
    print(*tables(archive), sep="\n")
