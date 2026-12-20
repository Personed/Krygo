"""Validate the 1.1 candidate archive and reproduce the CSV and report."""
import argparse
import csv
import hashlib
import io
import json
import math
from pathlib import Path
from statistics import median
import sys
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1]))
import compare_host as host
import compare_tools as tools
import vertice
import regressions

BASE = "f2095de4580f72f5a2ef22f4431d3105113908b9"
HEAD = "1d6d55de63f6cee810cde73ef5f9b33fdafa84c2"
TEST_MERGE = "88921cdf547d30236b995cf754df9736ecf1cd73"
RUN = 50678990671
SYSTEMS = {
    "linux": ("Linux", "Linux", "x86_64"),
    "windows": ("Windows", "Windows", "AMD64"),
    "macos": ("macOS", "Darwin", "arm64"),
}
SIDES = ("before", "after")


def check_series(series, count):
    assert len(series) == count and all(type(n) is int and n > 0 for n in series)


def load(include_local=True):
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
        build = json.loads((root / "build.json").read_bytes())
        assert build["commit"] == TEST_MERGE and build["version"] == "krygo 1.1.0"
        assert build["platform"] == {"linux": "Linux-X64", "macos": "macOS-ARM64",
                                     "windows": "Windows-X64"}[system]
        assert len(bytes.fromhex(build["sha256"])) == 32
        assert build["rustc"].splitlines()[0] == cli["rustc"]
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
            assert data["rustc"] == cli["rustc"], path
            assert env["system"] == os_name and env["laps_sha256"] == laps, path
            assert (data["samples"], data["build_samples"]) == (launches, builds), path
            assert data["target"] == (suite if suite in ("host", "native", "tools") else "rust")
            assert data.get("list_length") == (2**21 if suite.endswith("large") else None)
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
                    if system == "linux":
                        check_series(item["peak_kib"], launches)
                    assert item["bytes"] > 0 and len(bytes.fromhex(item["sha256"])) == 32
                    if system == "linux" and suite == "host":
                        assert item["live_bytes"] == item["cached"] == 0
                        assert item["peak_bytes"] <= item["reserved_peak"] <= item["peak_bytes"] + 131072
            table = tools.table if suite == "tools" else host.table
            assert table(data) == (path / "summary.md").read_text(encoding="utf-8"), path
            result[system][suite] = rows
        result[system]["cache"] = json.loads((root / "tools/samples.json").read_bytes())["cache_bytes"]
        result[system]["edits"], result[system]["api"] = scenarios(root, os_name, machine)
    if include_local:
        result["local"] = dict(zip(("edits", "api"), scenarios(HERE / "linux/local", "Linux", "x86_64", local=True)))
    return result


def values(row, metric):
    for side in SIDES:
        item = row[side] if metric is None else row[side][metric]
        yield item if isinstance(item, list) else [item]


def provenance(include_local=True):
    manifest = json.loads((HERE / "sources.json").read_bytes())
    assert (manifest["run"], manifest["head"]) == (RUN, HEAD)
    assert len(manifest["archives"]) == 13
    assert len({item["id"] for item in manifest["archives"].values()}) == 13
    files = {f.relative_to(HERE).as_posix() for platform in SYSTEMS
             for f in (HERE / platform).rglob("*") if f.is_file()}
    assert len(files) == (76 if include_local else 74) and files == manifest["files"].keys()
    for filename, meta in manifest["files"].items():
        assert hashlib.sha256((HERE / filename).read_bytes()).hexdigest() == meta["sha256"], filename
        if filename.startswith("linux/local/"):
            assert meta["archive"] == "local"
        else:
            archive = manifest["archives"][meta["archive"]]
            assert archive["id"] > 0 and len(bytes.fromhex(archive["digest"].removeprefix("sha256:"))) == 32


def scenarios(path, system, machine, local=False):
    edits = json.loads((path / "edits.json").read_bytes())
    api = json.loads((path / "api.json").read_bytes())
    assert (edits["system"], edits["machine"]) == (system, machine)
    assert (edits["teams"], edits["functions"], edits["edited_module"]) == (24, 2304, 1936)
    assert edits["module_sha256"] == "7e4d522f5f6ae3607399e1a74a43ca7b9227cb73348be8f2619967504f6498f9"
    assert edits["samples"] == 60
    assert [r["workload"] for r in edits["rows"]] == ["check", "unchanged", "edited"]
    for row in edits["rows"]:
        for side in SIDES:
            check_series(row[side], 60)
        assert math.isclose(row["delta_pct"], 100 * change(row, None), abs_tol=1e-10)
    validate_api(api, system, machine, local)
    return edits, api


def validate_api(api, system, machine, local=False, rounds=4, count=200, control=False):
    assert (api["system"], api["machine"]) == (system, machine)
    assert api["source_sha256"] == "0e147ddc94ab95d329d556b5a10676e07ee8bd2bfbc70ac154dd03391dcca589"
    candidate = "krygo 1.0.2" if control else "krygo 1.1.0"
    assert [api["versions"][s] for s in SIDES] == ["krygo 1.0.2", candidate]
    names = [*SIDES, "rust", "node", "python"] + ([] if local else ["go"])
    assert api["versions"].keys() == api["startups_ns"].keys() == set(names)
    for name in names:
        check_series(api["startups_ns"][name], rounds)
    payloads = {
        "/health": (31, "960c1f1f4c431c7d039c70e0e37743c2704c9bfb72f894d4b8965529e84f962a"),
        "/profile": (260, "afa1152619f4b2f5a4c17278869706808ef01b2a3126872d106a2fbce2145994"),
    }
    for route in payloads:
        for side in SIDES:
            check_series(api["allocations"][side][route], 16)
    expected = {(name, route, clients, i) for name in names for route in payloads
                if name in SIDES or route == "/health" for clients in (1, 8) for i in range(rounds)}
    for row in api["rows"]:
        key = tuple(row[k] for k in ("name", "route", "clients", "round"))
        assert key in expected
        expected.remove(key)
        assert (row["payload_bytes"], row["payload_sha256"]) == payloads[row["route"]]
        check_series([row[k] for k in ("wall_ns", "rss_before", "rss_after")], 3)
        times = row["samples_ns"]
        check_series(times, count)
        assert math.isclose(row["requests_per_second"], count * 1e9 / row["wall_ns"])
        for p in (50, 95, 99):
            assert sorted(times)[math.ceil(count*p/100)-1] == row[f"p{p}_ns"]
    assert not expected


def change(row, metric="run_ns"):
    before, after = map(median, values(row, metric))
    return after / before - 1


def measure(system, suite, case, metric, unit, pair, source):
    a, b = pair
    assert len(a) == len(b) and a and min(a+b) > 0
    ma, mb = median(a), median(b)
    mad = [median(abs(x-m) for x in series) for m, series in ((ma, a), (mb, b))]
    wins = sum(y < x for x, y in zip(a, b)) if unit == "ms" else ""
    if unit == "requests/s":
        wins = sum(y > x for x, y in zip(a, b))
    scale = 1e6 if unit == "ms" else 1
    fields = [f"{n/scale:.7f}".rstrip("0").rstrip(".") for n in (ma, mb, *mad)]
    return [system, suite, case, metric, unit, len(a), *fields[:2],
            f"{100*(mb/ma-1):.4f}", *fields[2:], wins, source]


def measurements(data):
    for system, suites in data.items():
        root = system if system != "local" else "linux/local"
        for suite, rows in suites.items():
            if suite in ("api", "cache"):
                continue
            if suite == "edits":
                rows = {r["workload"]: r for r in rows["rows"]}
            src = suite + ".json" if suite in ("edits", "rebuild") else suite + "/samples.json"
            metrics = {"tools": [None], "edits": [None], "rebuild": ["build_ns", "sizes"]}.get(
                suite, ["build_ns", "run_ns", "bytes"])
            if system == "linux" and "run_ns" in metrics:
                metrics.append("peak_kib")
            for case, row in rows.items():
                for metric in metrics:
                    unit = {"sizes": "bytes", "bytes": "bytes", "peak_kib": "KiB"}.get(metric, "ms")
                    name = {"sizes": "size", "bytes": "size", "peak_kib": "peak_rss",
                            "build_ns": "build"}.get(metric, "process")
                    yield measure(system, suite, case, name, unit, list(values(row, metric)), root + "/" + src)
            if suite in ("edits", "tools"):
                sizes = suites["cache"] if suite == "tools" else suites["edits"]["cache_bytes"]
                yield measure(system, suite, "cache", "size", "bytes", list(values(sizes, None)), root + "/" + src)
        api = suites["api"]
        src = root + "/api.json"
        yield measure(system, "api", "startup", "first_response", "ms",
                      list(values(api["startups_ns"], None)), src)
        for route in ("/health", "/profile"):
            yield measure(system, "api", route, "allocations", "calls",
                          list(values(api["allocations"], route)), src)
            for clients in (1, 8):
                pairs = regressions.http_pairs(api["rows"], route, clients)
                for key in ("wall_ns", "p50_ns", "p95_ns", "p99_ns", "requests_per_second", "rss_before", "rss_after"):
                    unit = "ms" if key.endswith("_ns") else ("bytes" if key.startswith("rss") else "requests/s")
                    yield measure(system, "api", f"{route} x{clients}", key.removesuffix("_ns"), unit,
                                  [[r[key] for r in side] for side in pairs], src)


def csv_text(rows):
    out = io.StringIO()
    writer = csv.writer(out, lineterminator="\n")
    writer.writerow(["system", "suite", "workload", "metric", "unit", "samples_per_version",
                     "v1.0.2_median", "v1.1.0_median", "change_pct", "v1.0.2_mad", "v1.1.0_mad",
                     "better_pairs", "source"])
    writer.writerows(rows)
    return out.getvalue()


def tables(data, rows):
    output = []
    lookup = {tuple(row[:4]): row for row in rows}
    assert len(rows) == len(lookup)

    def table(columns, body):
        def line(fields):
            return "| " + " | ".join(map(str, fields)) + " |"
        output.append(line(columns))
        output.append(line(["---"] + ["---:"] * (len(columns)-1)))
        output.extend(line(row) for row in body)
        output.append("")

    def pct(value):
        return f"{value:+.1f}%" if abs(value) >= 0.05 else "0.0%"

    def show(system, suite, case, metric="process", precision=3, scale=1):
        row = lookup[system, suite, case, metric]
        a, b = (float(n)/scale for n in row[6:8])
        return f"{a:,.{precision}f} → {b:,.{precision}f} ({pct(float(row[8]))})"

    def platforms():
        for name, (label, _, _) in SYSTEMS.items():
            yield name, label

    def speed(s, suite, metric):
        return pct(100*median(change(row, metric) for row in data[s][suite].values()))

    output.extend(["## Editing a large module", "",
                   "Median elapsed milliseconds per fresh CLI process. The edited module contains 1,936 of "
                   "2,304 scoring functions. Each version used its own incremental cache. "
                   "The first two pairs were discarded before collecting 60 pairs.", ""])
    table(["Platform", "No cache", "Unchanged", "One function edited", "Faster edits", "Cache bytes"],
          ([f"[{label}]({s}/edits.json)", *(show(s, "edits", c) for c in ("check", "unchanged", "edited")),
            f"{lookup[s, 'edits', 'edited', 'process'][11]}/60",
            show(s, "edits", "cache", "size", 0).split(" (")[0]] for s, label in platforms()))
    output.extend([f"The separate [Linux repeat](linux/local/edits.json) recorded "
                   f"{show('local', 'edits', 'edited')} ms for the same edit. It is excluded from the hosted totals.", "",
                   "## Checking a distributed project", "",
                   "Median milliseconds for 20 pairs on 24 packages with 96 helpers each. Cold creates a new cache. "
                   "Edited and last change different leaf modules. Buffer changes the root in memory. "
                   "Multiple changes both leaves. Interface renames an exported function.", ""])
    table(["Command", *(f"[{label}]({s}/tools/summary.md)" for s, label in platforms())],
          ([f"`{case}`", *(show(s, "tools", case) for s in SYSTEMS)] for case in tools.EDIT_CASES))
    output.extend(["## Compiler cost", "",
                   "Four clean offline release builds per version, after a warm-up. "
                   "The cache column refers to the distributed project. The binary is the compiler itself.", ""])
    table(["Platform", "Clean build (s)", "Compiler (KiB)", "Cache (bytes)"],
          ([f"[{label}]({s}/rebuild.json)", show(s, "rebuild", "compiler", "build", 2, 1000),
            show(s, "rebuild", "compiler", "size", 1, 1024),
            show(s, "tools", "cache", "size", 0).split(" (")[0]] for s, label in platforms()))
    output.extend(["## Generated programs", "",
                   "Each cell is the median of the per-program percentage changes for build time and process "
                   "time, in that order. The two Rust runs used different runners. The first used 6 builds "
                   "and 20 launches per program, the repeat used 8 and 40. C11 and direct native used 6 and 20.", ""])
    table(["Platform", "Rust (10)", "Rust repeat (10)", "C11 (10)", "Direct native (4)"],
          ([label, *(f"[{speed(s, suite, 'build_ns')} / {speed(s, suite, 'run_ns')}]({s}/{suite}/summary.md)"
                     for suite in ("rust", "repeat", "host", "native"))] for s, label in platforms()))
    output.extend(["Selected Rust process times in milliseconds. Both list programs use 2,097,152 entries "
                   "and 40 pairs. The Vértice CLI plays 180 seasons and 720 races. "
                   "The last column is an independent 40-pair repeat of that championship.", ""])
    table(["Platform", "List update and sum", "Inspect", "Vértice (20)", "Vértice (40)"],
          ([label, show(s, "large", "list"), show(s, "large", "inspect"), show(s, "vertice", "vertice"),
            show(s, "stable/programs", "vertice")] for s, label in platforms()))
    output.extend(["## Vértice HTTP", "",
                   "Four alternating rounds per version. Each row uses the median of four per-round metrics. "
                   "Higher throughput is better. The latency columns are in milliseconds. "
                   "These short, local HTTP runs are sensitive to scheduling.", ""])
    table(["Platform", "Route × clients", "Requests/s", "p50", "p95", "p99"],
          ([f"[{label}]({s}/api.json)", f"`{route}` × {clients}",
            *(show(s, "api", f"{route} x{clients}", m, 0 if m == "requests_per_second" else 3)
              for m in ("requests_per_second", "p50", "p95", "p99"))]
           for s, label in platforms() for route in ("/health", "/profile") for clients in (1, 8)))
    output.extend(["Time to the first successful health response includes startup. Allocation counts come from "
                   "separate instrumented processes with 16 samples per route. RSS is measured after each "
                   "eight-client profile round and includes the runtime.", ""])
    table(["Platform", "Startup (ms)", "Health allocations", "Profile allocations", "Profile RSS (MiB)"],
          ([label, show(s, "api", "startup", "first_response"),
            *(show(s, "api", route, "allocations", 0) for route in ("/health", "/profile")),
            show(s, "api", "/profile x8", "rss_after", 2, 1024**2)] for s, label in platforms()))
    output.extend(["## Slowdown checks", "",
                   "The [CI detector](../../regressions.py) flags median time increases of at least 10% "
                   "when at least 75% of pairs are slower. It covers program builds, executions, CLI timings "
                   "and HTTP wall time and p95. Clean compiler builds and cache size are reported separately. "
                   "This scan covers every paired suite in the archive, including the additional Linux runs. "
                   "Short series can trigger a warning from noise. See the CSV for dispersion and pair counts.", ""])
    for s, label in platforms():
        alerts = [a.replace('1 clients', '1 client') for a in regressions.analyze(HERE / s) if a]
        output.append(f"- **{label}** " + (", ".join(f"`{a}`" for a in alerts) or "No warnings."))
    return "\n".join(output).rstrip()


def main():
    if not __debug__:
        raise RuntimeError("Verification requires assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true", help="regenerate CSV and measured tables")
    args = parser.parse_args()
    provenance()
    data = load()
    rows = list(measurements(data))
    assert len(rows) == 630
    path = HERE / "README.md"
    report = path.read_text(encoding="utf-8")
    start, end = "<!-- measurements -->", "<!-- /measurements -->"
    assert report.count(start) == report.count(end) == 1
    head, tail = report.split(start)[0], report.split(end)[1]
    expected = head + start + "\n\n" + tables(data, rows) + "\n\n" + end + tail
    for file, content in ((HERE / "comparison.csv", csv_text(rows)), (path, expected)):
        if args.write:
            file.write_bytes(content.encode())
        else:
            assert file.read_text(encoding="utf-8") == content, file
    print(f"Verified {len(rows)} comparisons across three platforms, including a separate Linux repeat.")


if __name__ == "__main__":
    main()
