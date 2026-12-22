"""Validate PR 18 raw paired measurements and reproduce the published tables."""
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
from zipfile import ZipFile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1]))
import compare_host as host
import compare_tools as tools
import vertice
import regressions
from api import phases

from collect import BASE, INITIAL, FOLLOW_UP, entries
import retest

LEVELS = {"api": (1, 8, 32, 128), "confirmation": (1, 8, 32, 128), "balanced": (1, 8)}
SYSTEMS = {
    "linux": ("Linux", "Linux", "x86_64"),
    "windows": ("Windows", "Windows", "AMD64"),
    "macos": ("macOS", "Darwin", "arm64"),
}
SIDES = ("before", "after")


def check_series(series, count):
    assert len(series) == count and all(type(n) is int and n > 0 for n in series)


def load(directory, snapshot):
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
        "fib-map": ({k: host.WORKLOADS[k] for k in ("fib", "map")}, 60, 6),
    }
    with TemporaryDirectory() as tmp:
        fixture = tools.fixture(Path(tmp) / "league")
    laps = hashlib.sha256(host.lap_data()).hexdigest()
    result = {}
    for system, (_, os_name, machine) in SYSTEMS.items():
        root = directory / system
        cli = json.loads((root / "rebuild.json").read_bytes())
        assert (cli["system"], cli["machine"]) == (os_name, machine)
        build = json.loads((root / "build.json").read_bytes())
        assert build == json.loads((root / "replica.json").read_bytes())
        assert build["commit"] == snapshot.merge and build["version"] == "krygo 1.3.0"
        assert build["platform"] == {"linux": "Linux-X64", "macos": "macOS-ARM64",
                                     "windows": "Windows-X64"}[system]
        assert len(bytes.fromhex(build["sha256"])) == 32
        assert build["rustc"].splitlines()[0] == cli["rustc"]
        for side, revision in zip(SIDES, (BASE, snapshot.merge)):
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
            assert (data["baseline"], env["revision"]) == (BASE, snapshot.merge), path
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
    return result


def values(row, metric):
    for side in SIDES:
        item = row[side] if metric is None else row[side][metric]
        yield item if isinstance(item, list) else [item]


def scenarios(path, system, machine):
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
    series = {"api": api, "confirmation": json.loads((path / "confirmation/api.json").read_bytes())}
    if system == "Windows":
        series["balanced"] = json.loads((path / "balanced/api.json").read_bytes())
    for label, data in series.items():
        validate_api(data, system, machine, label)
    controls = []
    if system == "Windows":
        controls = [(path / sub, ("/health", n)) for sub, n in [("phases", 1), ("phases-8", 8)]]
    if system == "Darwin":
        controls = [(phases.case_dir(path / "control", *case), case) for case in phases.MATRIX]
    expected = {row["route"]: row["payload_sha256"] for row in api["rows"] if row["name"] == "before"}
    for sub, case in controls:
        # Only the macOS matrix collects process CPU counters. Both
        # formats include the route, concurrency and all socket phases.
        phases.summarize(sub, case if system == "Darwin" else None)
        for label in (*SIDES, "control"):
            run = json.loads((sub / (label + ".json")).read_bytes())
            assert (run["system"], run["machine"]) == (system, machine)
            assert (run["route"], run["clients"]) == case
            assert run["versions"] == {k: api["versions"][k] for k in SIDES}
            assert run["source_sha256"] == api["source_sha256"]
            assert run["payload_sha256"] == expected[case[0]]
    return edits, series


def validate_api(api, system, machine, label, count=200):
    rounds = 4 if label == "api" else 12
    assert (api["system"], api["machine"]) == (system, machine)
    assert api["source_sha256"] == "0e147ddc94ab95d329d556b5a10676e07ee8bd2bfbc70ac154dd03391dcca589"
    assert [api["versions"][s] for s in SIDES] == ["krygo 1.2.0", "krygo 1.3.0"]
    names = [*SIDES, "rust", "node", "python", "go"]
    assert api["versions"].keys() == api["startups_ns"].keys() == set(names)
    for name in names:
        check_series(api["startups_ns"][name], rounds)
    payloads = {
        "/health": (31, "960c1f1f4c431c7d039c70e0e37743c2704c9bfb72f894d4b8965529e84f962a"),
        "/profile": (260, "afa1152619f4b2f5a4c17278869706808ef01b2a3126872d106a2fbce2145994"),
    }
    for route in payloads:
        for side in SIDES:
            # A warmed reply may reuse every buffer. Zero is valid for an
            # allocation count, never for a timing or a missing observation.
            calls = api["allocations"][side][route]
            assert isinstance(calls, list) and len(calls) == 16
            assert all(type(n) is int and n >= 0 for n in calls)
    expected = {(name, route, clients, i) for name in names for route in payloads
                if name in SIDES or route == "/health"
                for clients in (LEVELS[label] if name in SIDES else (1, 8))
                for i in range(rounds)}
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
    assert len(a) == len(b) and a, (system, suite, case, metric)
    if suite == "heap" or metric == "allocations":
        assert all(type(n) is int and n >= 0 for n in a+b)
    else:
        assert min(a+b) > 0, (system, suite, case, metric)
    ma, mb = median(a), median(b)
    mad = [median(abs(x-m) for x in series) for m, series in ((ma, a), (mb, b))]
    wins = sum(y < x for x, y in zip(a, b)) if unit == "ms" else ""
    if unit == "requests/s":
        wins = sum(y > x for x, y in zip(a, b))
    slower = sum(y > x for x, y in zip(a, b)) if unit == "ms" else ""
    alert = ""
    if unit == "ms" and (metric in ("build", "process", "wall", "p95") or suite.startswith("scale")):
        alert = "slowdown" if regressions.compare(case, a, b) else ""
    scale = 1e6 if unit == "ms" else 1
    fields = [f"{n/scale:.7f}".rstrip("0").rstrip(".") for n in (ma, mb, *mad)]
    return [system, suite, case, metric, unit, len(a), *fields[:2],
            f"{100*(mb/ma-1):.4f}" if ma else "", *fields[2:], wins, alert, source, slower]


def measurements(data):
    for system, suites in data.items():
        root = system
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
        for case, row in suites["host"].items():
            if system == "linux":
                for key in ("calls", "requested_bytes", "peak_bytes", "reserved_peak", "collections", "reused"):
                    pair = list(values(row, key))
                    unit = "bytes" if key in ("peak_bytes", "requested_bytes", "reserved_peak") else "count"
                    yield measure(system, "heap", case, key, unit, pair, root + "/host/samples.json")
        for label, api in suites["api"].items():
            yield from http_measurements(system, label, api)


def http_measurements(system, label, api):
    src = system + ("/" if label == "api" else "/" + label + "/") + "api.json"
    yield measure(system, label, "startup", "first_response", "ms",
                  list(values(api["startups_ns"], None)), src)
    for route in ("/health", "/profile"):
        yield measure(system, label, route, "allocations", "calls",
                      list(values(api["allocations"], route)), src)
        for clients in LEVELS[label]:
            pairs = regressions.http_pairs(api["rows"], route, clients)
            for key in ("wall_ns", "p50_ns", "p95_ns", "p99_ns", "requests_per_second", "rss_before", "rss_after"):
                unit = "ms" if key.endswith("_ns") else ("bytes" if key.startswith("rss") else "requests/s")
                yield measure(system, label, f"{route} x{clients}", key.removesuffix("_ns"), unit,
                              [[r[key] for r in side] for side in pairs], src)


def csv_text(rows):
    out = io.StringIO()
    writer = csv.writer(out, lineterminator="\n")
    writer.writerow(["system", "suite", "workload", "metric", "unit", "samples_per_version",
                     "v1.2.0_median", "v1.3.0_median", "change_pct", "v1.2.0_mad", "v1.3.0_mad",
                     "better_pairs", "warning", "source", "slower_pairs"])
    writer.writerows(rows)
    return out.getvalue()


def geometric_change(series):
    return 100 * math.expm1(sum(math.log(float(r[7]) / float(r[6])) for r in series) / len(series))


def unpack(root, snapshot, focused=False):
    manifest = json.loads((snapshot.folder / "sources.json").read_bytes())
    assert (manifest["run"], manifest["head"], manifest["merge"], manifest["baseline"]) == (
        snapshot.run, snapshot.head, snapshot.merge, BASE)
    expected = {}
    for system in SYSTEMS:
        with ZipFile(snapshot.folder / (system + ".zip")) as z:
            members = list(entries(system, focused))
            assert sorted(z.namelist()) == sorted(name for name, _, _ in members)
            for name, archive, entry in members:
                raw = z.read(name)
                filename = system + "/" + name
                expected[filename] = dict(archive=archive, entry=entry,
                                          sha256=hashlib.sha256(raw).hexdigest())
                dest = root / filename
                dest.parent.mkdir(parents=True, exist_ok=True)
                dest.write_bytes(raw)
    assert expected == manifest["files"]
    archives = manifest["archives"]
    assert archives.keys() == {item["archive"] for item in expected.values()}
    assert len(set(a["id"] for a in archives.values())) == len(archives)
    for meta in archives.values():
        assert meta["size"] > 0 and meta["id"] > 0
        assert meta["digest"].startswith("sha256:") and len(bytes.fromhex(meta["digest"][7:])) == 32
    return manifest


def scale(system, root):
    """Check every workload, matching each confirmation to its original series."""
    src = system + "/scale.json"
    data = json.loads((root / src).read_bytes())
    build = json.loads((root / system / "build.json").read_bytes())
    assert (data["system"], data["machine"]) == SYSTEMS[system][1:]
    assert data["compilers"]["after"] == dict(version=build["version"], sha256=build["sha256"])
    assert data["compilers"]["before"]["version"] == "krygo 1.2.0"
    assert len(bytes.fromhex(data["compilers"]["before"]["sha256"])) == 32
    expected = {("utf8-10MB", "elapsed_ns"): 6, ("native-lists", "elapsed_ns"): 12,
                ("idle-250ms", "second_client_ns"): 6}
    for n in (10000, 50000):
        case = f"project-{n}"
        info = data["projects"][case]
        assert info["functions"] == n
        helpers = n - tools.PACKAGES - 1
        count = math.ceil(helpers / tools.PACKAGES)
        source = "".join(f"pub fn score{j}(n: Int) -> Int {{ return n * {j+1} + 0 }}\n" for j in range(count))
        assert info["module_sha256"] == hashlib.sha256(source.encode()).hexdigest()
        check_series(info["server_edits_ns"], 12)
        yield measure(system, "scale", case, "cache", "bytes", list(values(info["cache_bytes"], None)), src)
        for action in ("check", "unchanged", "edited"):
            expected[(case + "-" + action, "elapsed_ns")] = 6
    for n in (100000, 1000000):
        for metric in ("verify_ns", "replay_ns"):
            expected[(f"events-{n}", metric)] = 4
    for case in ("persistent-1", "persistent-8", "persistent-32", "persistent-128",
                 "persistent-512", "streams-32", "https-bearer-8"):
        for metric in ("p95_session_ns", "ns_per_request"):
            expected[(case, metric)] = 4

    flagged = {r["workload"] for r in data["rows"] if r["warning"]}
    for first in data["rows"]:
        case, metric = first["workload"], first["metric"]
        n = expected.pop((case, metric))
        trials = [("scale", first, n)]
        assert ("confirmation" in first) == (case in flagged)
        if case in flagged:
            trials.append(("scale-repeat", first["confirmation"], 12))
        for label, row, count in trials:
            assert (row["workload"], row["metric"]) == (case, metric)
            a, b = [row[k] for k in SIDES]
            check_series(a, count)
            check_series(b, count)
            assert row["warning"] == regressions.compare(case + " " + metric, a, b)
            name = "per_request" if metric == "ns_per_request" else metric.removesuffix("_ns")
            yield measure(system, label, case, name, "ms", [a, b], src)
            if metric == "ns_per_request":
                yield measure(system, label, case, "throughput", "requests/s",
                              [[1e9/t for t in series] for series in (a, b)], src)
    assert not expected
    assert data["http"]["idle_ms"] == 250
    assert data["http"]["turns"] == {"persistent": 3, "streams": 1, "https-bearer": 2}
    assert data["http"]["after_env"] == {"KRYGO_HTTP_WORKERS": "4", "KRYGO_HTTP_QUEUE": "1024",
                                        "KRYGO_HTTP_IDLE_TIMEOUT_MS": "10000"}
    for side in SIDES:
        profile = data["http"]["memory"][side]
        rss = profile["rss_bytes"]
        check_series(rss, 9)
        assert profile["requests_per_sample"] == 1024
        growing = rss[-1] - rss[0] > 8 * 1024**2 and sum(b > a for a, b in zip(rss, rss[1:])) >= 6
        assert profile["growth_warning"] == growing
    assert data["heap"].keys() == host.HOST_CASES.keys()
    for case, row in data["heap"].items():
        for side in SIDES:
            stats = row[side]
            assert stats["live"] == stats["cached"] == 0
            assert 0 < stats["peak"] <= stats["reserved_peak"] <= stats["peak"] + 131072
        assert 0 <= row["after"]["max_us"] <= row["after"]["total_us"]
        assert row["after"]["allocations"] > 0
        for key in ("peak", "reserved_peak", "collections"):
            unit = "bytes" if key != "collections" else "count"
            yield measure(system, "scale-heap", case, key, unit, list(values(row, key)), src)
def collector_control():
    raw = (HERE / "gc-linux.json").read_bytes()
    assert hashlib.sha256(raw).hexdigest() == "a70b625e1731fbc63e09999965f57794fc5058cd5e673ea87c96cad745faa2da"
    data = json.loads(raw)
    assert (data["system"], data["machine"], data["target"]) == ("Linux", "x86_64", "host")
    row = data["row"]
    assert row["workload"] == "gc" and row["expected"] == host.HOST_CASES["gc"]
    assert data["compilers"]["before"]["revision"] == BASE
    for side in SIDES:
        sample = row[side]
        check_series(sample["run_ns"], 60)
        check_series(sample["build_ns"], 2)
        assert sample["live_bytes"] == sample["cached"] == 0
        assert sample["peak_bytes"] <= sample["reserved_peak"] <= sample["peak_bytes"] + 131072
    before, after = (row[side]["run_ns"] for side in SIDES)
    a, b = median(before), median(after)
    return ("A separate [local Linux run](../gc-linux.json) measured the same GC workload at "
            f"`{data['compilers']['after']['revision'][:7]}` with GCC 14.2 and Rust 1.100.0. "
            f"The median changed from {a/1e6:.3f} to {b/1e6:.3f} ms ({b/a-1:+.1%}, "
            f"{sum(y>x for x, y in zip(before, after))}/60 pairs slower). "
            "It used `benchmarks/compare_host.py` with two measured builds and 60 alternating pairs. "
            "These extra samples are separate from the Actions measurements and CSV.")


def summary(rows, detail, file_count, snapshot):
    """Build the public report from a fixed selection of the paired measurements."""
    index = {(r[0], r[1], r[2], r[3]): r for r in rows}
    assert len(index) == len(rows)

    def delta(row):
        return f"{float(row[8]):+.1f}%"

    def cell(row):
        return f"{float(row[6]):,.3f} → {float(row[7]):,.3f} ({delta(row)})"

    def line(title, lookup):
        lines.append("| " + title + " | " + " | ".join(lookup(s) for s in SYSTEMS) + " |")

    def timed(title, case, metric="elapsed", suite="scale"):
        line(title, lambda s: cell(index[s, suite, case, metric]))

    def changes(title, case, metric, suite="scale"):
        line(title, lambda s: delta(index[s, suite, case, metric]))

    def aggregate(title, suite, metric):
        def group(system):
            selected = [r for r in rows if r[0] == system and r[1] == suite and r[3] == metric]
            return f"{geometric_change(selected):+.1f}%"
        line(title, group)

    table = ["", "| Workload | Linux x86-64 | Windows x86-64 | macOS ARM64 |", "| --- | ---: | ---: | ---: |"]
    link = "https://github.com/Personed/Krygo"
    if snapshot == INITIAL:
        links = ("[Full comparison after the Windows changes](follow-up/README.md) · "
                 "[Windows HTTP retests](http.md)")
        note = ("The Windows HTTP client ran out of socket resources during the first run (WinError 10055). "
                "The Windows replica and its dependent checks ran again. The report uses the complete "
                "replacement series, without combining partial samples.")
        highlights = ("The Windows eight-client HTTP test and the unchanged 10,000-function macOS check "
                      "each crossed the slowdown threshold twice.")
        prefix, flag = "", ""
    else:
        links = "[Original comparison](../README.md) · [Windows HTTP retests](../http.md)"
        note = ("All rows in the CSV come from the revised scheduler run. "
                "The separate Windows retests also include the earlier revisions.")
        highlights = ("The [Windows HTTP retests](../http.md) compare the original and revised "
                      "schedulers against the release on the same runners.")
        prefix, flag = "../", " --follow-up"
    lines = [
        "# Krygo 1.3.0 vs 1.2.0", "",
        f"[PR #18]({link}/pull/18) · [Measured revision {snapshot.head[:7]}]({link}/commit/{snapshot.head}) · "
        f"[Actions run {snapshot.run}]({link}/actions/runs/{snapshot.run}) · [All {len(rows):,} comparisons](comparison.csv)", "",
        links, "",
        f"GitHub built the PR test merge `{snapshot.merge}` against [v1.2.0]({link}/commit/{BASE}). "
        f"Independent compiler builds matched on each platform. {note}", "",
        "Each cell shows the 1.2 and 1.3 medians in milliseconds unless another unit is specified. "
        "Lower times and byte counts are better. Higher throughput is better. "
        "The [warnings and retests](#warnings-and-retests) section lists repeated slowdowns.", "",
        "## Highlights", *table]
    changes("Check 50,000 functions", "project-50000-check", "elapsed")
    changes("Edit one of 50,000 functions", "project-50000-edited", "elapsed")
    changes("Cache bytes for 50,000 functions", "project-50000", "cache")
    changes("Native lists with 30,000 entries", "native-lists", "elapsed")
    changes("Verify one million events", "events-1000000", "verify")
    changes("Persistent HTTP session p95, 32 clients", "persistent-32", "p95_session")
    aggregate("C11 managed peak, six programs", "scale-heap", "peak")
    build_comment = ("Building Krygo itself took longer on all three platforms. "
                     if all(float(index[s, "rebuild", "compiler", "build"][8]) > 0 for s in SYSTEMS) else "")
    lines += ["", "All three platforms used less cache space on large projects and verified recordings faster. "
              f"{build_comment}{highlights} "
              "See [the goals](#performance-goals) for the smaller edit workload and the remaining targets.",
              "", "## Compiler", *table]
    for n in (10000, 50000):
        for action, label in [("check", "fresh check"), ("unchanged", "unchanged"), ("edited", "one edit")]:
            timed(f"{n:,} functions, {label}", f"project-{n}-{action}")
        line(f"{n:,} functions, cache (bytes)", lambda s: " → ".join(
            f"{v:,}" for v in (detail[s]['projects'][f'project-{n}']['cache_bytes'][k] for k in SIDES)))
        line(f"{n:,} functions, persistent edit in 1.3 only",
             lambda s: f"{median(detail[s]['projects'][f'project-{n}']['server_edits_ns'])/1e6:.3f} ms")
    timed("Edit in a 1,936-function module, 60 pairs", "edited", "process", "edits")
    changes("Cache bytes for the 2,304-function fixture", "cache", "size", "edits")
    timed("Build the compiler", "compiler", "build", "rebuild")
    changes("Compiler size", "compiler", "size", "rebuild")
    lines += ["", "One-shot checks include process startup. Persistent checks keep typed code in memory and have "
              "no 1.2 equivalent. Compiler builds measure the time to build Krygo itself. The next table shows "
              "the geometric mean of per-program ratios for building and running applications.", "",
              "## Build and run applications", *table]
    for suite, label in [("rust", "Default backend"), ("repeat", "Default on a second runner"),
                         ("host", "C11"), ("native", "Native scalar programs")]:
        aggregate(label + ", build", suite, "build")
        aggregate(label + ", execution", suite, "process")
    if snapshot == FOLLOW_UP:
        timed("Rolling telemetry window, C11 GC", "gc", "process", "host")
    timed("Vértice championship", "vertice", "process", "vertice")
    timed("UTF-8, 10 MB", "utf8-10MB")
    timed("30,000 names and scores, native target", "native-lists")
    for n in (100000, 1000000):
        timed(f"Verify {n:,} events", f"events-{n}", "verify")
        timed(f"Replay {n:,} events", f"events-{n}", "replay")
    lines += ["", "## Memory", *table]
    aggregate("C11 managed peak, six programs", "scale-heap", "peak")
    aggregate("C11 reserved peak, six programs", "scale-heap", "reserved_peak")
    for case in ("strings", "gc", "list", "map", "inspect", "utf8"):
        changes(case + " managed peak", case, "peak", "scale-heap")

    def rss(system):
        def growth(side):
            a = detail[system]["http"]["memory"][side]["rss_bytes"]
            return f"{(a[-1] - a[0])/1024:+,.0f}"
        return growth("before") + " → " + growth("after")

    line("HTTP RSS change, KiB from 1,024 to 9,216 requests", rss)
    profile = index["linux", "heap", "strings", "calls"]
    warnings = [s + " " + k for s in SYSTEMS for k in SIDES if detail[s]["http"]["memory"][k]["growth_warning"]]
    lines += ["", f"On Linux the allocator wrapper counted {int(profile[6]):,} → {int(profile[7]):,} calls "
              f"for strings ({delta(profile)}). The wrapper measures calls in the generated program. "
              "C11 diagnostics reported zero live and cached bytes at exit. "
              + ("RSS growth warnings on " + ", ".join(warnings) + "." if warnings else
                 "No sustained RSS growth warning was triggered.") + " These samples cannot exclude slower leaks.", ""]
    if snapshot == FOLLOW_UP:
        counts = []
        for metric in ("peak_bytes", "collections", "calls"):
            row = index["linux", "heap", "gc", metric]
            counts.append(f"{int(row[6]):,} → {int(row[7]):,}")
        lines += ["The Linux GC workload kept a rolling window and a snapshot of older records. "
                  f"Managed peak was {counts[0]} bytes, collections {counts[1]}, "
                  f"and allocator calls {counts[2]}. The execution table shows the timing cost.", "",
                  collector_control(), ""]
    lines += ["## HTTP", "",
              "The scale suite compares the serial 1.2 listener with four opt-in 1.3 workers. Each persistent "
              "client completes three requests on its connection. The session p95 includes setup and all three responses. "
              "The Vértice API uses fresh connections with default settings in both versions.", *table]
    for n in (1, 8, 32, 128, 512):
        timed(f"{n} {'client' if n == 1 else 'clients'}, persistent p95", f"persistent-{n}", "p95_session")
        changes(f"{n} {'client' if n == 1 else 'clients'}, persistent requests/s", f"persistent-{n}", "throughput")
    timed("Second client during 250 ms of idle time", "idle-250ms", "second_client")
    timed("32 streams, p95", "streams-32", "p95_session")
    timed("TLS 1.3 with Bearer checks, eight clients, p95", "https-bearer-8", "p95_session")
    for route in ("/health", "/profile"):
        timed(f"Vértice `{route}`, 32 clients, p95 (12 pairs)", route + " x32", "p95", "confirmation")
        changes(f"Vértice `{route}`, 128 clients, requests/s (12 pairs)",
                route + " x128", "requests_per_second", "confirmation")
    if snapshot == FOLLOW_UP:
        lines += ["", "### Windows Vértice controls", "",
                  "Each round requests `/health` 200 times over new connections with default settings. "
                  "Compare the regular 12-pair retest with the order-balanced run and the independent "
                  "18-round socket measurements. Each cell gives the median change against 1.2.0 and the "
                  "number of slower pairs.", "",
                  "| Clients | Metric | 12-pair retest | Balanced order | Socket phases |",
                  "| ---: | --- | ---: | ---: | ---: |"]
        for n in (1, 8):
            control = detail["windows"]["phases"][n]
            for metric, label in (("wall", "Wall time"), ("p95", "p95")):
                cells = []
                for suite in ("confirmation", "balanced"):
                    row = index["windows", suite, f"/health x{n}", metric]
                    cells.append(f"{delta(row)} ({row[-1]}/{row[5]})")
                a, b = (control[side][metric + "_ns"] for side in SIDES)
                cells.append(f"{median(b)/median(a)-1:+.1%} ({sum(y>x for x,y in zip(a,b))}/{len(a)})")
                lines.append(f"| {n} | {label} | " + " | ".join(cells) + " |")
    lines += ["", "## Performance goals", "",
              "The scorecard uses the first paired series even when the retest is faster. Check and cache targets "
              "use the 2,304-function fixture with 1,936 functions in the edited file. Build and memory figures use "
              "geometric means over the ten default programs and six C11 workloads respectively.", *table]
    changes("Fresh check, target −15%", "check", "process", "edits")
    changes("One body edit, target −25%", "edited", "process", "edits")
    changes("Check cache, target −30%", "cache", "size", "edits")
    aggregate("Application build, target −10%", "rust", "build")
    line("String allocation calls, target −20%", lambda s: delta(profile) if s == "linux" else "Uninstrumented")
    aggregate("Managed peak, target −15%", "scale-heap", "peak")
    changes("Persistent p95 at 32 clients, target −25%", "persistent-32", "p95_session")
    changes("Persistent requests/s at 128 clients, target +50%", "persistent-128", "throughput")
    lines += ["", "## Warnings and retests", "",
              "A warning requires a median slowdown of at least 10% with at least 75% of pairs slower. "
              "The scale suite repeats flagged workloads with 12 additional pairs. The Vértice API suite "
              "always runs both four and twelve pairs. The default Rust backend has a second independent runner. "
              "The CSV retains both series and leaves percentage change blank for a zero baseline.", ""]
    repeats = []
    for system in SYSTEMS:
        alerts = [r for r in rows if r[0] == system and r[12]]
        count = sum(r[1] == "scale" for r in alerts)
        label = "warning" if len(alerts) == 1 else "warnings"
        lines.append(f"- {SYSTEMS[system][0]} had {len(alerts)} {label} across all series, "
                     f"including {count} in the initial scale tests.")
        for initial, repeat in [("scale", "scale-repeat"), ("api", "confirmation"), ("rust", "repeat")]:
            for r in alerts:
                if r[1] == initial:
                    other = index.get((system, repeat, r[2], r[3]))
                    if other:
                        repeats.append((r, other))
    if repeats:
        confirmed = [r for r, other in repeats if other[12]]
        if confirmed:
            lines += ["", "The following warnings crossed both thresholds again.", ""]
            for row in confirmed:
                lines.append(f"- {SYSTEMS[row[0]][0]} · {row[1]} · `{row[2]}` · {row[3]}")
        else:
            lines += ["", "No matched warning crossed both thresholds in its retest."]
        lines += ["", "| System | Suite | Case | Metric | Initial | Retest | Slower pairs in retest | Repeated warning |",
                  "| --- | --- | --- | --- | ---: | ---: | ---: | --- |"]
        for first, other in sorted(repeats, key=lambda pair: not pair[1][12]):
            a, b = float(other[6]), float(other[7])
            lines.append(f"| {SYSTEMS[first[0]][0]} | {first[1]} | {first[2]} | {first[3]} | {delta(first)} | "
                         f"{a:.3f} → {b:.3f} ms ({delta(other)}) | "
                         f"{other[14]}/{other[5]} | {'yes' if other[12] else 'no'} |")
    lines += ["", "The table covers initial warnings with a matching retest. Other warnings, individual "
              "medians, median absolute deviations and sample counts appear in [comparison.csv](comparison.csv). "
              "Shared-runner load can affect short measurements. The Windows and macOS archives include "
              "18-round socket phase controls.", "", "## Reproduce", "",
              "[Linux](linux.zip) · [Windows](windows.zip) · [macOS](macos.zip) · [Source manifest](sources.json) · "
              f"[Scale methodology]({prefix}../../scale.md)", "",
              "Run `python -X utf8 benchmarks/results/v1.3.0/verify.py` from the checkout with Python 3.12. "
              f"The verifier checks {file_count} original member digests, paired workload coverage, expected "
              "program answers, compiler identities, response hashes and collector bounds. It rebuilds the CSV "
              "and the report in memory for both runs, then verifies the Windows retests. "
              "Use `--write` to regenerate the tables. Each ZIP preserves the selected "
              "reports and their original line endings. The first component in a CSV source path names the "
              "corresponding ZIP.", "",
              "To repack the GitHub artifacts before they expire, save each artifact and its API metadata as "
              "`ID.zip` and `ID.json` in a separate directory and run "
              f"`python benchmarks/results/v1.3.0/collect.py DIRECTORY{flag}`. The collector checks each download "
              "against GitHub's SHA-256 and checks the compiler bytes against the build record."]
    return "\n".join(lines) + "\n"


def verify(snapshot, write=False):
    with TemporaryDirectory() as temp:
        root = Path(temp)
        manifest = unpack(root, snapshot)
        rows = list(measurements(load(root, snapshot)))
        detail = {}
        for system in SYSTEMS:
            rows.extend(scale(system, root))
            detail[system] = json.loads((root / system / "scale.json").read_bytes())
        if snapshot == FOLLOW_UP:
            detail["windows"]["phases"] = {
                n: phases.summarize(root / "windows" / name)
                for n, name in ((1, "phases"), (8, "phases-8"))
            }
        files = {"comparison.csv": csv_text(rows),
                 "README.md": summary(rows, detail, len(manifest["files"]), snapshot)}
        for name, content in files.items():
            path = snapshot.folder / name
            if write:
                path.write_bytes(content.encode("utf-8"))
            assert path.read_bytes() == content.encode("utf-8"), name
        print(f"Verified {len(manifest['files'])} reports and {len(rows)} comparisons from run {snapshot.run}")


def main():
    if not __debug__:
        raise SystemExit("Verification requires assertions")
    parser = argparse.ArgumentParser()
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()
    for snapshot in (INITIAL, FOLLOW_UP):
        verify(snapshot, args.write)
    retest.verify(args.write)


if __name__ == "__main__":
    main()
