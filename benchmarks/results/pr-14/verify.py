"""Check both PR #14 baselines and regenerate the tables from the measured samples."""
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

BASE = "79289b99625a3c0394d971b100ee22a54bd3406d"
STABLE = "8effbd07b3a1e4e2b0913b816d2af47060ce81dc"
TEST_MERGE = "aed98be6baab133fcb48c8ac28b472285bcb9727"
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
    large = host.list_answers(2**21)
    suites = {
        "rust": (host.WORKLOADS, 20, 6),
        "repeat": (host.WORKLOADS, 40, 8),
        "host": (host.WORKLOADS, 20, 6),
        "native": (host.NATIVE_CASES, 20, 6),
        "vertice": ({"vertice": vertice.TRANSCRIPT}, 20, 6),
        "tools": (dict.fromkeys(tools.EDIT_CASES), 20, 6),
        "original": (host.list_answers(4096), 120, 6),
        "large": (large, 40, 6),
        "stable/large": (large, 40, 6),
        "stable/programs": ({k: host.RUST_CASES[k] for k in ("race", "fib", "vertice")}, 40, 6),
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
            base = STABLE if suite.startswith("stable/") else BASE
            assert (data["baseline"], env["revision"]) == (base, TEST_MERGE), path
            assert data["rustc"] == cli["rustc"], path
            assert env["system"] == os_name and env["laps_sha256"] == laps, path
            assert (data["samples"], data["build_samples"]) == (launches, builds), path
            assert data["target"] == (suite if suite in ("host", "native", "tools") else "rust")
            assert data.get("list_length") == (2**21 if suite.endswith("large") else None)
            for side in (SIDES if base == BASE else ["after"]):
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
                    if system == "linux":
                        check_series(item["peak_kib"], launches)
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


def pct(delta):
    return "0.0%" if abs(delta) < 0.0005 else f"{delta:+.1%}"


def aggregate(rows, metric):
    return median(change(r, metric) for r in rows.values())


def faster(row):
    before, after = values(row, "run_ns")
    return sum(b < a for a, b in zip(before, after))


def times(row, metric="run_ns", scale=1e6):
    a, b = map(median, values(row, metric))
    return f"{a / scale:.3f} → {b / scale:.3f} ({pct(change(row, metric))})"


def format_value(n, unit):
    if unit == "ms":
        return f"{n / 1e6:.7f}"
    return str(int(n)) if unit == "bytes" else str(n)


def comparison(data):
    out = io.StringIO()
    writer = csv.writer(out, lineterminator="\n")
    writer.writerow(["baseline", "system", "suite", "workload", "metric", "unit", "samples_per_version",
                     "base_median", "pr14_median", "change_pct", "base_mad", "pr14_mad",
                     "faster_pairs", "source"])
    for system, suites in data.items():
        for suite, rows in suites.items():
            baseline = "v1.0.1" if suite.startswith("stable/") else "PR #13"
            source = "rebuild.json" if suite == "rebuild" else suite + "/samples.json"
            metrics = {"tools": [None], "rebuild": ["build_ns", "sizes"]}.get(
                suite, ["build_ns", "run_ns", "bytes"])
            if system == "linux" and "run_ns" in metrics:
                metrics.append("peak_kib")
            for case, row in rows.items():
                for metric in metrics:
                    unit = {"sizes": "bytes", "bytes": "bytes", "peak_kib": "KiB"}.get(metric, "ms")
                    samples = list(values(row, metric))
                    medians = list(map(median, samples))
                    mads = [median(abs(x - m) for x in xs) for xs, m in zip(samples, medians)]
                    name = {"sizes": "size", "bytes": "size", "peak_kib": "peak_rss",
                            "build_ns": "build"}.get(metric, "process")
                    base, candidate, mad_a, mad_b = [format_value(n, unit) for n in medians + mads]
                    wins = sum(b < a for a, b in zip(*samples)) if unit == "ms" else ""
                    writer.writerow([baseline, system, suite, case, name, unit, len(samples[0]),
                                     base, candidate, f"{100 * change(row, metric):.4f}",
                                     mad_a, mad_b, wins, system + "/" + source])
    return out.getvalue()


def line(*cells):
    return "| " + " | ".join(map(str, cells)) + " |"


def focus(suites, case, stable):
    if case in ("list", "inspect"):
        suite = "stable/large" if stable else "large"
    elif stable:
        suite = "stable/programs"
    else:
        suite = "vertice" if case == "vertice" else "repeat"
    return suites[suite][case]


def tables(data):
    cases = ("list", "inspect", "vertice", "fib", "race")
    for stable in (False, True):
        for key, d in data.items():
            yield line(SYSTEMS[key][0], *(pct(change(focus(d, c, stable))) for c in cases))

    for key, d in data.items():
        for case in cases:
            suite = "stable/large" if case in ("list", "inspect") else "stable/programs"
            row = d[suite][case]
            yield line(SYSTEMS[key][0], f"[{case}]({key}/{suite}/summary.md)",
                       times(row), f"{faster(row)}/40", times(row, "build_ns"))

    for key, d in data.items():
        cli = d["rebuild"]["compiler"]
        sizes = [median(item) for item in values(cli, "sizes")]
        yield line(SYSTEMS[key][0], *(pct(aggregate(d[s], metric)) for s in ("rust", "repeat")
                                     for metric in ("build_ns", "run_ns")),
                   times(cli, "build_ns", 1e9),
                   f"{sizes[0]:,.0f} → {sizes[1]:,.0f} ({pct(change(cli, 'sizes'))})")

    for case in host.WORKLOADS:
        yield line(f"`{case}`", *(" / ".join(pct(change(d[s][case])) for s in ("rust", "repeat"))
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
        assert published == list(tables(archive)), "Published tables differ from the samples"
    print(*tables(archive), sep="\n")
