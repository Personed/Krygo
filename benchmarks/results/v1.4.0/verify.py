"""Validate PR 19 raw paired measurements and reproduce the published tables."""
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

from collect import BASE, Snapshot, entries, package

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
        assert build["commit"] == snapshot.merge and build["version"] == "krygo 1.4.0"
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
    assert [api["versions"][s] for s in SIDES] == ["krygo 1.3.0", "krygo 1.4.0"]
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
    if suite in ("heap", "scale-heap") or metric == "allocations":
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
                     "v1.3.0_median", "v1.4.0_median", "change_pct", "v1.3.0_mad", "v1.4.0_mad",
                     "better_pairs", "warning", "source", "slower_pairs"])
    writer.writerows(rows)
    return out.getvalue()


def geometric_change(series):
    return 100 * math.expm1(sum(math.log(float(r[7]) / float(r[6])) for r in series) / len(series))


def unpack(root, snapshot):
    manifest = json.loads((snapshot.folder / "sources.json").read_bytes())
    assert (manifest["run"], manifest["head"], manifest["merge"], manifest["baseline"]) == (
        snapshot.run, snapshot.head, snapshot.merge, BASE)
    expected = {}
    for system in SYSTEMS:
        with ZipFile(snapshot.folder / (system + ".zip")) as z:
            members = list(entries(system))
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
    assert data["compilers"]["before"]["version"] == "krygo 1.3.0"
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
        expected[(case + "-server-edit", "elapsed_ns")] = 12
        yield measure(system, "scale", case, "cache", "bytes", list(values(info["cache_bytes"], None)), src)
        for action in ("check", "unchanged", "edited"):
            expected[(case + "-" + action, "elapsed_ns")] = 6
    for n in (100000, 1000000):
        for metric in ("verify_ns", "replay_ns"):
            expected[(f"events-{n}", metric)] = 4
    for metric in ("build_ns", "run_ns"):
        expected[("native-maps", metric)] = 6
    for case in ("serial-1", "serial-32", "persistent-1", "persistent-8", "persistent-32", "persistent-128",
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
    assert data["http"]["before_env"] == data["http"]["after_env"]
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
            assert 0 <= stats["max_us"] <= stats["total_us"]
            assert stats["allocations"] > 0
        for key in ("peak", "reserved_peak", "collections", "allocations", "reused", "total_us", "max_us"):
            unit = "bytes" if key in ("peak", "reserved_peak") else "µs" if key.endswith("_us") else "count"
            yield measure(system, "scale-heap", case, key, unit, list(values(row, key)), src)


def render(snapshot):
    with TemporaryDirectory() as directory:
        root = Path(directory)
        manifest = unpack(root, snapshot)
        data = load(root, snapshot)
        extra = json.loads((root / "linux/gc-repeat/samples.json").read_bytes())
        assert extra["target"] == "host"
        assert extra["baseline"] == BASE
        assert extra["environment"]["revision"] == snapshot.merge
        assert extra["environment"]["system"] == "Linux"
        assert extra["samples"] == 60 and extra["build_samples"] == 6
        assert extra["linux_stats"]
        assert extra["rustc"] == data["linux"]["rebuild"]["compiler"]["rustc"]
        assert len(extra["rows"]) == 1
        row = extra["rows"][0]
        assert row["workload"] == "gc" and row["expected"] == host.WORKLOADS["gc"]
        for side in SIDES:
            sample = row[side]
            for key, count in (("run_ns", 60), ("build_ns", 6), ("peak_kib", 60)):
                check_series(sample[key], count)
            assert sample["live_bytes"] == sample["cached"] == 0
            assert 0 < sample["peak_bytes"] <= sample["reserved_peak"] <= sample["peak_bytes"] + 131072
        assert host.table(extra) == (root / "linux/gc-repeat/summary.md").read_text(encoding="utf-8")
        data["linux"]["gc-repeat"] = {"gc": row}
        rows = list(measurements(data))
        for system in SYSTEMS:
            rows.extend(scale(system, root))
        memory = {s: json.loads((root / s / "scale.json").read_bytes())["http"]["memory"] for s in SYSTEMS}
        for clients, folder in ((1, "phases"), (8, "phases-8")):
            control = phases.summarize(root / "windows" / folder)
            for label in ("after", "control"):
                for key, metric in (("wall_ns", "wall"), ("p95_ns", "p95")):
                    rows.append(measure("windows", "socket-" + label, f"/health x{clients}", metric, "ms",
                                          [control["before"][key], control[label][key]],
                                          f"windows/{folder}/{label}.json"))
        for key in ("calls", "peak_bytes", "reserved_peak", "collections"):
            rows.append(measure("linux", "gc-repeat", "gc", key,
                                  "bytes" if key.endswith("_bytes") else "count",
                                  list(values(row, key)), "linux/gc-repeat/samples.json"))

    index = {(r[0], r[1], r[2], r[3]): r for r in rows}
    assert len(index) == len(rows)
    assert len(manifest["files"]) == 104
    url = "https://github.com/Personed/Krygo"
    lines = [
        "# Krygo 1.4.0 candidate vs 1.3.0", "",
        f"[PR #19]({url}/pull/19) · [Actions run {snapshot.run}]({url}/actions/runs/{snapshot.run}) · "
        f"[Measured head {snapshot.head[:9]}]({url}/commit/{snapshot.head}) · [Baseline v1.3.0]({url}/commit/{BASE})", "",
        f"The test merge was `{snapshot.merge}`. The compiler and its independent rebuild had identical "
        f"SHA-256 hashes on each platform. The [CSV](comparison.csv) contains {len(rows):,} comparisons "
        f"from {len(manifest['files'])} original files. [Source manifest](sources.json) · "
        "[Linux](linux.zip) · [Windows](windows.zip) · [macOS](macos.zip)", "",
        "The largest reductions are in the build time of the ordered map example and in verification of a log "
        "with repeated output. Building Krygo itself took longer and produced larger executables on all three "
        "platforms. The 32-client persistent HTTP test on macOS also showed a slowdown in the confirmation run.", "",
        "Cells give median values for 1.3.0 → 1.4.0, then the change relative to 1.3.0. Times are milliseconds "
        "unless marked otherwise. Lower is better except for requests per second. A ⚠ marks a monitored time "
        "that rose by at least 10% with at least 75% of paired samples slower. Timings are advisory. "
        "The CSV includes pair counts, median absolute deviations, warnings and original filenames.", "",
    ]

    def cell(r):
        if r is None:
            return "—"
        fmt = ",.0f" if r[4] in ("requests/s", "bytes", "count") else ",.3f"
        return (f"{float(r[6]):{fmt}} → {float(r[7]):{fmt}} ({float(r[8]):+.1f}%)"
                + (" ⚠" if r[12] else ""))

    def table(title, items):
        lines.extend(["## " + title, "", "| Workload | Linux x86-64 | Windows x86-64 | macOS ARM64 |",
                      "| --- | ---: | ---: | ---: |"])
        for name, suite, case, metric in items:
            values = [index.get((s, suite, case, metric)) for s in SYSTEMS]
            assert any(values) and (suite == "scale-repeat" or all(values)), (case, metric)
            lines.append("| " + name + " | " + " | ".join(map(cell, values)) + " |")
        lines.append("")

    table("Compiler and editor", [
        ("Clean compiler build, four pairs", "rebuild", "compiler", "build"),
        ("Compiler size, bytes", "rebuild", "compiler", "size"),
        ("Full check, 50k functions", "scale", "project-50000-check", "elapsed"),
        ("Unchanged, 50k", "scale", "project-50000-unchanged", "elapsed"),
        ("Edit from disk, 50k", "scale", "project-50000-edited", "elapsed"),
        ("Server edit, 10k", "scale", "project-10000-server-edit", "elapsed"),
        ("Server edit, 50k", "scale", "project-50000-server-edit", "elapsed"),
        ("Edit, 2,304 functions, 60 pairs", "edits", "edited", "process"),
        ("Signature edit", "tools", "interface", "process"),
    ])
    lines.extend(["The first two rows measure Krygo itself. Both compiler servers remained running for 12 "
                  "alternating edits after two warmups. Each request rechecked one body. The disk tests "
                  "include starting the CLI. They exercise separate caches.", ""])
    table("Generated programs and replay", [
        ("Native map build", "scale", "native-maps", "build"),
        ("Native map execution", "scale", "native-maps", "run"),
        ("Native lists, 30k entries", "scale", "native-lists", "elapsed"),
        ("Vértice, 720 races", "vertice", "vertice", "process"),
        ("C11 rolling telemetry", "host", "gc", "process"),
        ("UTF-8, 10 MB", "scale", "utf8-10MB", "elapsed"),
        ("Verify 1M events", "scale", "events-1000000", "verify"),
        ("Replay 1M events", "scale", "events-1000000", "replay"),
    ])
    lines.extend(["The map workload performs 16,384 updates, keeps a snapshot, removes 256 keys and checks "
                  "the total 81995244. The native target selected C11 on 1.3 and direct code on 1.4. "
                  "Verification can coalesce identical frames. This input repeats one output event a million "
                  "times. Replay executes the C11 application and checks its complete output.", "",
                  "Geometric mean change across the same programs in each suite. Each program has equal weight.", "",
                  "| Suite | Metric | Linux | Windows | macOS |", "| --- | --- | ---: | ---: | ---: |"])
    for suite, label in [("host", "C11"), ("native", "Native scalar"), ("rust", "Rust"), ("repeat", "Rust repeat")]:
        for metric in ("build", "process"):
            changes = [geometric_change([r for r in rows if r[0] == s and r[1] == suite and r[3] == metric])
                       for s in SYSTEMS]
            lines.append(f"| {label} | {metric} | " + " | ".join(f"{x:+.1f}%" for x in changes) + " |")
    lines.append("")
    table("C11 managed heap", [
        (label + ", peak bytes", "scale-heap", case, "peak")
        for label, case in [("UTF-8", "utf8"), ("Strings", "strings"), ("List", "list"),
                            ("Map", "map"), ("Read-only list", "inspect"), ("Telemetry", "gc")]
    ])
    lines.extend(["The six C11 programs ended with zero live and cached bytes. The peak counts managed "
                  "allocations. Process RSS, reserved storage and direct arena usage have different scopes. "
                  "See the [direct memory tests](../../../tests/native14.py) for the 1 MiB arena exercise.", ""])
    table("HTTP with identical settings", [
        ("Serial, 32 clients, session p95", "scale", "serial-32", "p95_session"),
        *[(f"Persistent, {n} client{'s' if n > 1 else ''}, session p95", "scale", f"persistent-{n}", "p95_session")
          for n in (1, 8, 32, 128, 512)],
        ("Persistent, 32 clients, requests/s", "scale", "persistent-32", "throughput"),
        ("Streaming, 32 clients, session p95", "scale", "streams-32", "p95_session"),
        ("TLS 1.3, 8 clients, session p95", "scale", "https-bearer-8", "p95_session"),
        ("Vértice /health, 1 client, wall", "confirmation", "/health x1", "wall"),
        ("Vértice /health, 8 clients, p95", "confirmation", "/health x8", "p95"),
        ("Vértice /profile, 1 client, p95", "confirmation", "/profile x1", "p95"),
    ])
    lines.extend(["Both persistent servers use four I/O workers, a queue of 1,024 and a 10-second idle deadline. "
                  "The handler and client are identical. This comparison exercises keep-alive. The new opt-in "
                  "parallel handler API is covered by [service tests](../../../tests/services14.py). Each "
                  "session includes connection setup and three requests. Throughput is the median of per-round "
                  "rates. Vértice uses the default listener, 200 connections per round and 12 confirmation pairs.", ""])
    for s in SYSTEMS:
        assert not any(memory[s][side]["growth_warning"] for side in SIDES)
    lines.extend(["Neither version exceeded the sustained RSS warning threshold on any runner after 9,216 "
                  "requests. This short run cannot exclude slower leaks.", ""])
    items = []
    for case, metric in dict.fromkeys((r[2], r[3]) for r in rows if r[1] == "scale-repeat"):
        items.append((case + " · " + metric.replace("_", " "), "scale-repeat", case, metric))
    if items:
        table("Twelve additional pairs after a scale warning", items)
    lines.extend(["A dash means the first round did not trigger a repeat for that workload on that platform. "
                  "Additional rounds are reported separately. The CSV preserves every initial result.", "",
                  "## Slowdowns to investigate", "",
                  "- Clean compiler builds crossed the warning threshold on all three operating systems. "
                  "The binary size increased on each one.",
                  "- macOS persistent HTTP at 32 clients repeated the time-per-request warning. The native map "
                  "execution median was still higher in the repeat, with six of twelve pairs slower.",
                  "- Windows Vértice /health with one client repeated the wall-time warning. It did not recur "
                  "in the balanced-order control. With eight clients the balanced control flagged p95, while "
                  "the ordinary confirmation did not. Treat the Windows HTTP results as sensitive to ordering.", "",
                  "All flagged pairs are listed below, including those that did not repeat.", "",
                  "| Platform | Suite | Workload | Metric | Change | Slower pairs |",
                  "| --- | --- | --- | --- | ---: | ---: |"])
    for r in rows:
        if r[12]:
            lines.append(f"| {r[0]} | {r[1]} | {r[2]} | {r[3]} | {float(r[8]):+.1f}% | {r[14]}/{r[5]} |")
    lines.extend(["", "## Reproduce", "",
                  "Run from the repository root with Python 3.12. The verifier checks the manifest and "
                  "per-file hashes, original sample counts, program outputs, HTTP payloads, compiler revisions, "
                  "independent binary hashes and the generated CSV and Markdown.", "",
                  "```sh", "python -X utf8 benchmarks/results/v1.4.0/verify.py", "```", "",
                  "To recollect the same run, download the artifacts in [sources.json](sources.json) and "
                  "their original GitHub API metadata as ID.zip and ID.json in a separate directory. The "
                  "collector checks archive sizes, digests and compiler bytes before selecting reports.", "",
                  "```sh", "python -X utf8 benchmarks/results/v1.4.0/verify.py --collect DIRECTORY "
                  f"--run {snapshot.run} --head {snapshot.head} --merge {snapshot.merge}", "```", "",
                  "See [scale methodology](../../scale.md) and [paired application benchmarks](../../README.md).", ""])
    return {"comparison.csv": csv_text(rows), "README.md": "\n".join(lines)}


def main():
    if not __debug__:
        raise SystemExit("Verification requires assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--collect", type=Path)
    parser.add_argument("--head")
    parser.add_argument("--merge")
    parser.add_argument("--run", type=int)
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()
    if args.collect:
        if not all((args.head, args.merge, args.run)):
            parser.error("--collect requires --head, --merge and --run")
        snap = Snapshot(HERE, args.head, args.merge, args.run)
    else:
        metadata = json.loads((HERE / "sources.json").read_bytes())
        snap = Snapshot(HERE, metadata["head"], metadata["merge"], metadata["run"])
    # Narrative findings describe this revision and these particular reruns.
    if snap != Snapshot(HERE, "e60c7d135e684fe6120c8ca552db5b67a47895d8",
                        "012b9f8ab4470d70b455aca62d5147b79d1961b8", 51128166737):
        raise ValueError("This report is pinned to the measured PR 19 revision")
    if args.collect:
        package(args.collect, snap)
    for name, content in render(snap).items():
        path = HERE / name
        raw = content.encode("utf-8")
        if args.write or args.collect:
            path.write_bytes(raw)
        assert path.read_bytes() == raw, name
    print(f"Verified 1.4.0 comparison from run {snap.run}")


if __name__ == "__main__":
    main()
