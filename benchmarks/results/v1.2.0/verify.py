"""Validate PR 17 raw paired measurements and reproduce the published tables."""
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
from api import phases
import keepalive

BASE = "e4d6d2234defff1e7d7df68f0929e595ad69afde"
HEAD = "c7630f3c66c2bbbb6e72d062b84919f17861df97"
TEST_MERGE = "bbdb8f92473af16cb504921fd180e58813efac0f"
RUN = 50719001147
HISTORY = {"b7b1f56": 50701903846, "57b61ba": 50702893174, "51feb26": 50705060901,
           "bc95044": 50705574883, "c75532e": 50706830851, "21601d3": 50711026463,
           "559f04d": 50711694653, "c1f46c2": 50712991150,
           "5283264": 50713689216, "7bf5870": 50715044183}
EARLIER_BUILDS = {"bc95044": "dcb05b772de78e715b9b612211f158f7699d3e05",
                  "c75532e": "d8d99024700408fa67ffa43814e7c4ab43f5b081",
                  "21601d3": "e2be4448ee4672c68e8b3edcbdd616fa8a651daa",
                  "559f04d": "cf6c8f2198de311367814fd22af9d2369cca0010",
                  "c1f46c2": "062579df79cfc9a869f20e957e02c0776c4f671d",
                  "5283264": "569470c5fb6be18406726319ec0a7e364ebe163c",
                  "7bf5870": "1e6ff8df734f0402e09c8b400bc47131052b6bf2"}
LEVELS = {"api": (1, 8, 32, 128), "confirmation": (1, 8, 32, 128), "balanced": (1, 8),
          "early_confirmation": (1, 8, 32)}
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
        assert build == json.loads((root / "replica.json").read_bytes())
        assert build["commit"] == TEST_MERGE and build["version"] == "krygo 1.2.0"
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
    return result


def values(row, metric):
    for side in SIDES:
        item = row[side] if metric is None else row[side][metric]
        yield item if isinstance(item, list) else [item]


def provenance():
    manifest = json.loads((HERE / "sources.json").read_bytes())
    assert (manifest["run"], manifest["head"], manifest["merge"], manifest["baseline"]) == (
        RUN, HEAD, TEST_MERGE, BASE)
    archives = manifest["archives"]
    assert len(archives) == len({a["id"] for a in archives.values()}) == 46
    files = {f.relative_to(HERE).as_posix() for folder in (*SYSTEMS, "previous")
             for f in (HERE / folder).rglob("*") if f.is_file()}
    assert len(files) == 137 and files == manifest["files"].keys()
    assert {m["archive"] for m in manifest["files"].values()} == archives.keys()
    for filename, meta in manifest["files"].items():
        content = (HERE / filename).read_bytes()
        assert hashlib.sha256(content).hexdigest() == meta["sha256"], filename
        if "original_sha256" in meta:
            assert hashlib.sha256(content.replace(b"\n", b"\r\n")).hexdigest() == meta["original_sha256"]
        archive = archives[meta["archive"]]
        expected = 50701032674 if filename.startswith("previous/") else RUN
        assert archive["run"] == HISTORY.get(Path(filename).stem.split("-")[0], expected)
        assert archive["id"] > 0 and len(bytes.fromhex(archive["digest"].removeprefix("sha256:"))) == 32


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
    return edits, series


def validate_api(api, system, machine, label, count=200):
    rounds = 4 if label == "api" else 12
    assert (api["system"], api["machine"]) == (system, machine)
    assert api["source_sha256"] == "0e147ddc94ab95d329d556b5a10676e07ee8bd2bfbc70ac154dd03391dcca589"
    assert [api["versions"][s] for s in SIDES] == ["krygo 1.1.0", "krygo 1.2.0"]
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
    assert len(a) == len(b) and a and min(a) > 0, (system, suite, case, metric)
    if metric == "allocations" and unit == "calls":
        assert all(type(n) is int and n >= 0 for n in b)
    else:
        assert min(b) > 0, (system, suite, case, metric)
    ma, mb = median(a), median(b)
    mad = [median(abs(x-m) for x in series) for m, series in ((ma, a), (mb, b))]
    wins = sum(y < x for x, y in zip(a, b)) if unit == "ms" else ""
    if unit == "requests/s":
        wins = sum(y > x for x, y in zip(a, b))
    alert = ""
    if metric in ("build", "process", "wall", "p95") and unit == "ms":
        alert = "slowdown" if regressions.compare(case, a, b) else ""
    scale = 1e6 if unit == "ms" else 1
    fields = [f"{n/scale:.7f}".rstrip("0").rstrip(".") for n in (ma, mb, *mad)]
    return [system, suite, case, metric, unit, len(a), *fields[:2],
            f"{100*(mb/ma-1):.4f}", *fields[2:], wins, alert, source]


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
                    if min(pair[0]+pair[1]) > 0:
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
                     "v1.1.0_median", "v1.2.0_median", "change_pct", "v1.1.0_mad", "v1.2.0_mad",
                     "better_pairs", "warning", "source"])
    writer.writerows(rows)
    return out.getvalue()


def geometric_change(series):
    return math.expm1(sum(math.log1p(float(r[8]) / 100) for r in series) / len(series))


def control_tables(out, table, paired, api):
    out.extend(["## macOS loopback controls", "",
                "Each of 18 rounds starts 1.1.0 twice and 1.2.0 once. The control uses the same 1.1.0 "
                "executable in a new process. Each of the six launch orders runs three times. "
                "The [raw data](macos/control/) cover 86,400 timed requests. "
                "Each cell compares medians against the first baseline label and counts slower pairs. "
                "Launch order varies, so the baseline label can run last.", ""])
    comparisons, spread, clocks, intervals = [], [], [], []
    binaries = {}
    labels = ("before", "control", "after")
    expected = {r["route"]: r["payload_sha256"] for r in api["rows"] if r["name"] == "before"}
    count = 0
    for case in phases.MATRIX:
        route, clients = case
        folder = phases.case_dir(HERE / "macos/control", *case)
        results = phases.summarize(folder, case)
        link = f"[{route} × {clients}](macos/control/{folder.name}/)"
        base = results["before"]
        row = [link]
        variation = [link]
        for metric in ("wall_ns", "p95_ns"):
            a, control = base[metric], results["control"][metric]
            gaps = [2 * abs(x - y) / (x + y) for x, y in zip(a, control)]
            variation.extend([f"{median(gaps):.1%}", f"{sum(gap >= 0.1 for gap in gaps)}/{len(gaps)}"])
            for label in ("control", "after"):
                a, b = base[metric], results[label][metric]
                cell = paired(a, b)
                row.append(f"**{cell}**" if regressions.compare(metric, a, b) else cell)
        comparisons.append(row)
        spread.append(variation)
        for label in labels:
            raw = json.loads((folder / (label + ".json")).read_bytes())
            assert (raw["system"], raw["machine"]) == ("Darwin", "arm64")
            assert raw["source_sha256"] == api["source_sha256"]
            assert raw["versions"] == {side: api["versions"][side] for side in SIDES}
            assert raw["payload_sha256"] == expected[route]
            digest = raw["binary_sha256"]
            assert len(bytes.fromhex(digest)) == 32
            assert binaries.setdefault(label, digest) == digest
            count += sum(len(r["samples_ns"]) for r in raw["rows"])

        def triple(values, divisor):
            return " / ".join(f"{n/divisor:.3f}" for n in values)

        clocks.append([link, *[triple((median(results[label][metric]) for label in labels), 1e6)
                               for metric in ("wall_ns", "p95_ns", "server_cpu_ns", "client_cpu_ns")]])
        n = phases.SAMPLES * len(phases.ROUNDS)
        intervals.append([link, *[triple((results[label]["phase_total_ns"][i] for label in labels), n * 1e6)
                                  for i in range(len(phases.PHASES))]])
    assert count == 86400 and binaries["before"] == binaries["control"] != binaries["after"]
    table(["Workload", "Control wall", "1.2 wall", "Control p95", "1.2 p95"], comparisons)
    out.extend(["Bold results meet the same 10% and 75% rule as the ordinary series. These diagnostics "
                "stay separate from the original 879 comparisons.", "",
                "The baseline can vary between launches even when the two medians are close. "
                "Each gap below is the absolute difference between the two 1.1.0 measurements in a round "
                "divided by their mean. The table shows the median gap and counts rounds at or above 10% "
                "in either direction.", ""])
    table(["Workload", "Wall gap", "Wall ≥ 10%", "P95 gap", "P95 ≥ 10%"], spread)
    out.extend(["All triples below use **1.1.0 / identical control / 1.2.0** in milliseconds. "
                "The first table shows medians over 18 rounds. Wall and CPU times cover batches of 200 "
                "requests. P95 ends at the last body byte. CPU clocks include user and system time.", ""])
    table(["Workload", "Wall", "P95", "Server CPU", "Client CPU"], clocks)
    out.extend(["The next table shows mean client intervals per request across all 3,600 samples per label. "
                "Connect includes client setup. Headers include waiting and parsing. Overlapping requests "
                "and thread scheduling contribute to these intervals. Summing them cannot recover server CPU time.", ""])
    table(["Workload", "Connect", "Send", "Headers", "Body", "Cleanup"], intervals)


def tables(data, rows):
    out = ["# Paired measurements", "",
           "[Interpretation](README.md) · [CSV](comparison.csv) · [Archive manifest](sources.json)", "",
           "Each cell reads from 1.1.0 to the measured 1.2.0 build. Times are in milliseconds unless marked otherwise. "
           "Lower times are faster. Each percentage compares two medians on the same runner.", ""]
    index = {tuple(r[:4]): r for r in rows}
    assert len(index) == len(rows)
    systems = list(SYSTEMS)
    platforms = ["Linux x86-64", "Windows x86-64", "macOS ARM64"]

    def table(labels, body):
        def line(values):
            return "| " + " | ".join(map(str, values)) + " |"
        out.extend([line(labels), line(["---"] + ["---:"] * (len(labels)-1))])
        out.extend(line(row) for row in body)
        out.append("")

    def percent(value):
        return "0.0%" if abs(value) < 0.05 else f"{value:+.1f}%"

    def value(r):
        fmt = ",.3f" if r[4] == "ms" else ",.0f"
        return f"{float(r[6]):{fmt}} → {float(r[7]):{fmt}} ({percent(float(r[8]))})"

    def summary(title, keys):
        out.extend(["## " + title, ""])
        table(["Measurement", *platforms],
              [[label, *[value(index[(sys, suite, case, metric)]) for sys in systems]]
               for label, suite, case, metric in keys])

    summary("Compiler and project checks", [
        ("Clean compiler build", "rebuild", "compiler", "build"),
        ("Compiler bytes", "rebuild", "compiler", "size"),
        ("Check 2,304 functions", "edits", "check", "process"),
        ("Unchanged graph", "edits", "unchanged", "process"),
        ("Edit one function", "edits", "edited", "process"),
        ("Graph cache bytes", "edits", "cache", "size"),
        ("24-package cache bytes", "tools", "cache", "size"),
    ])
    summary("Project commands", [(name, "tools", name, "process") for name in tools.EDIT_CASES])
    out.extend(["## Execution and build time by backend", "",
                "Geometric mean of workload median ratios. Each workload has equal weight within its suite. "
                "The Rust repeat used a second runner. The 720-race Vértice championship is a separate row.", ""])
    body = []
    for suite in ("rust", "repeat", "host", "native", "vertice", "large"):
        for metric in ("process", "build"):
            cells = []
            for system in systems:
                series = [r for r in rows if r[:2] == [system, suite] and r[3] == metric]
                cells.append(percent(100 * geometric_change(series)))
            body.append([f"{suite} · {metric} ({len(series)})", *cells])
    table(["Suite · metric (programs)", *platforms], body)
    for suite, title in [("rust", "Default Rust backend"), ("repeat", "Rust on a second runner"),
                         ("host", "C11"), ("native", "Direct native"), ("vertice", "Vértice"),
                         ("original", "4,096 list entries"), ("large", "2,097,152 list entries")]:
        summary(title, [(name, suite, name, "process") for name in data["linux"][suite]])
        out.extend([" · ".join(f"[{platform} builds and sizes]({system}/{suite}/summary.md)"
                               for system, platform in zip(systems, platforms)), ""])
    out.extend(["## C11 managed memory on Linux", "",
                "Instrumented runs are separate from time measurements. The managed heap excludes stacks, "
                "static literals and transient I/O buffers. The reserved peak also includes cached blocks. "
                "Both versions finished with zero live and cached bytes.", ""])
    table(["Program", "Peak bytes", "Reserved peak", "Allocator calls", "Collections"],
          [[case, *[value(index[("linux", "heap", case, key)]) if ("linux", "heap", case, key) in index
                    else "0 → 0" for key in ("peak_bytes", "reserved_peak", "calls", "collections")]]
           for case in data["linux"]["host"]])
    out.extend(["## macOS concurrent health checks", "",
                "The three /health signals repeated in the first two runs. Each row compares medians "
                "against 1.1.0 on the same runner. Wall time covers 200 fresh connections. "
                "P95 is the median of round percentiles. Counts show slower pairs. "
                "Only the last two rows contribute to the current CSV.", ""])
    runs = []
    for rev, run in HISTORY.items():
        labels = ["api"]
        if rev in ("51feb26", "bc95044", "c75532e"):
            labels.append("early_confirmation")
        elif rev in EARLIER_BUILDS:
            labels.append("confirmation")
        for label in labels:
            suffix = "" if label == "api" else "-confirmation"
            path = f"previous/macos/{rev}{suffix}.json"
            prior = json.loads((HERE / path).read_bytes())
            validate_api(prior, "Darwin", "arm64", label)
            runs.append((rev, run, path, prior))
    for label in ("api", "confirmation"):
        path = index[("macos", label, "/health x8", "wall")][-1]
        runs.append((HEAD[:7], RUN, path, data["macos"]["api"][label]))

    def paired(a, b):
        assert len(a) == len(b) and a
        slower = sum(y > x for x, y in zip(a, b))
        return f"{percent(100 * (median(b)/median(a)-1))} ({slower}/{len(a)})"

    body = []
    profiles = []
    for rev, run, path, api in runs:
        link = f"https://github.com/Personed/Krygo/actions/runs/{run}"
        rounds = len(api["startups_ns"]["after"])
        cells = [f"[{rev}]({link})", f"[{rounds}]({path})"]
        for clients, metric in [(8, "wall_ns"), (32, "wall_ns"), (32, "p95_ns")]:
            pair = regressions.http_pairs(api["rows"], "/health", clients)
            a, b = [[r[metric] for r in side] for side in pair]
            cells.append(paired(a, b))
        calls = [median(api["allocations"][side]["/health"]) for side in SIDES]
        cells.append(f"{calls[0]:g} → {calls[1]:g}")
        body.append(cells)
        if rev in EARLIER_BUILDS or rev == HEAD[:7]:
            if rounds == 12 and rev in ("bc95044", "c75532e"):
                continue
            pair = regressions.http_pairs(api["rows"], "/profile", 128)
            timings = [paired(*[[r[m] for r in side] for side in pair]) for m in ("wall_ns", "p95_ns")]
            calls = [median(api["allocations"][side]["/profile"]) for side in SIDES]
            profiles.append([*cells[:2], *timings, f"{calls[0]:g} → {calls[1]:g}"])
    table(["Revision", "Rounds", "8 · wall", "32 · wall", "32 · p95", "Allocation calls"], body)
    out.extend(["## macOS profile at 128 clients", "",
                "The first two revisions stopped at 32 clients in the twelve-round test. "
                "Since 21601d3, both series include 128 clients. Counts show slower pairs.", ""])
    table(["Revision", "Rounds", "Wall", "P95", "Allocation calls"], profiles)
    out.extend(["## macOS Rust build of race", "",
                "Each runner builds fresh outputs for both compilers. Counts show slower pairs.", ""])
    body = []
    for rev, merge in [*EARLIER_BUILDS.items(), (HEAD[:7], TEST_MERGE)]:
        cells = [rev]
        for suite, count in (("rust", 6), ("repeat", 8)):
            path = (f"macos/{suite}/samples.json" if rev == HEAD[:7]
                    else f"previous/macos/{rev}-{suite}.json")
            raw = json.loads((HERE / path).read_bytes())
            assert (raw["baseline"], raw["environment"]["revision"]) == (BASE, merge)
            assert raw["environment"]["system"] == "Darwin" and raw["target"] == "rust"
            [row] = [r for r in raw["rows"] if r["workload"] == "race"]
            assert row["expected"] == host.WORKLOADS["race"]
            a, b = values(row, "build_ns")
            check_series(a, count)
            check_series(b, count)
            cells.append(f"[{paired(a, b)}]({path})")
        body.append(cells)
    table(["Revision", "Main runner", "Second runner"], body)
    for title, label, metric in [
        ("HTTP wall time across four rounds", "api", "wall"),
        ("HTTP p95 across four rounds", "api", "p95"),
        ("HTTP throughput in requests per second", "api", "requests_per_second"),
        ("HTTP wall time across twelve confirmation rounds", "confirmation", "wall"),
        ("HTTP p95 across twelve confirmation rounds", "confirmation", "p95"),
    ]:
        summary(title, [
            (f"{route} · {n} client" + ("s" if n != 1 else ""), label, f"{route} x{n}", metric)
            for route in ("/health", "/profile") for n in LEVELS[label]])
    summary("HTTP startup and allocations", [
        ("First response", "api", "startup", "first_response"),
        ("/health calls", "api", "/health", "allocations"),
        ("/profile calls", "api", "/profile", "allocations")
    ])
    control_tables(out, table, paired, data["macos"]["api"]["api"])
    out.extend(["## Windows loopback checks", "",
                "Twelve balanced rounds vary the order of the servers. The separate phase measurements use "
                "18 rounds with a byte-identical copy of the baseline as a control.", ""])
    table(["Route", "Balanced p95", "Balanced wall time"],
          [[case, *[value(index[("windows", "balanced", case, metric)]) for metric in ("p95", "wall")]]
           for case in ("/health x1", "/health x8", "/profile x1", "/profile x8")])
    body = []
    for clients, path in [(1, "phases"), (8, "phases-8")]:
        directory = HERE / "windows" / path
        stats = phases.summarize(directory)
        info = json.loads((directory / "after.json").read_bytes())
        assert info["clients"] == clients and info["system"] == "Windows"
        assert info["versions"] == {"before": "krygo 1.1.0", "after": "krygo 1.2.0"}
        assert info["source_sha256"] == data["windows"]["api"]["api"]["source_sha256"]
        body.append([clients, *[f"{stats[k]['median_wall_ms']:.3f}" for k in (*SIDES, "control")]])
    table(["/health clients", "1.1.0 wall", "1.2.0 wall", "1.1.0 copy wall"], body)
    raw = (HERE / "keepalive.json").read_bytes()
    assert hashlib.sha256(raw).hexdigest() == "3d9647f469b3c0e54b09838e3b1314e57fa4ed0a2d53d481ddca6d27bc39b3bc"
    local = json.loads(raw)
    assert local["compilers"] == ["bec58b6646cc65af8c119bc07c070b1ef20c10e2ea07d9d4fa202015ad70bbac",
                                  json.loads((HERE / "linux/build.json").read_bytes())["sha256"]]
    assert local["system"] == "Linux" and local["machine"] == "x86_64"
    out.extend(["## Local Linux experiment with one sequential client", "",
                "The same client requests keep-alive in all three modes. The original server closes each "
                "connection. Only the last column of timings uses `serve_keep_alive`. The test checks socket "
                "identity on every request. Each p95 in milliseconds is the median of twelve rounds. "
                "These results are separate from the CI comparisons. [Local samples](keepalive.json)", ""])
    body = []
    for route, (baseline, ordinary, keep) in keepalive.check(local).items():
        body.append([route, f"{baseline/1e6:.3f}", f"{ordinary/1e6:.3f}", f"{keep/1e6:.3f}",
                     f"{keep/baseline-1:+.1%}", f"{keep/ordinary-1:+.1%}"])
    table(["Route", "1.1.0", "1.2.0 default", "1.2.0 persistent", "vs 1.1.0", "vs 1.2.0 default"], body)
    out.extend(["## Effect of the last compiler changes", "",
                "Each percentage is relative to 1.1.0 in its own job. The [previous run](previous/) used "
                "`53149b8` with tracing linked into every C11 executable. The current build links it on demand, "
                "batches incremental checks and preserves UTF-8 lengths through joins and trims. "
                "Different runners can contribute to the differences.", ""])
    body = []
    for system, platform in zip(systems, platforms):
        prior = HERE / "previous" / system
        edits = json.loads((prior / "edits.json").read_bytes())
        host_run = json.loads((prior / "host.json").read_bytes())
        assert host_run["baseline"] == BASE and host_run["environment"]["revision"] == \
            "7ce7af6bbeaf2c435a770b15a61a86257a3d53f4"
        assert host_run["target"] == "host" and len(host_run["rows"]) == 10
        assert edits["module_sha256"] == data[system]["edits"]["module_sha256"]
        assert edits["system"] == host_run["environment"]["system"] == SYSTEMS[system][1]
        prev = next(r for r in edits["rows"] if r["workload"] == "edited")
        for side in SIDES:
            check_series(prev[side], 60)
        early = math.expm1(sum(math.log1p(change(r, "build_ns")) for r in host_run["rows"]) / 10)
        latest = geometric_change([r for r in rows if r[:2] == [system, "host"] and r[3] == "build"])
        edit = float(index[(system, "edits", "edited", "process")][8])
        body.append([platform, f"{early:+.1%}", f"{latest:+.1%}", f"{change(prev, None):+.1%}", percent(edit)])
    table(["Platform", "Previous C11 build", "Final C11 build", "Previous edit", "Final edit"], body)
    alerts = [r for r in rows if r[-2]]
    out.extend(["## Slowdown signals", "",
                f"{len(alerts)} series meet both criteria. The median increased at least 10% and at least 75% "
                "of the pairs were slower. This screen covers build, process, HTTP wall and p95 times. "
                "Related signals can reflect the same underlying workload. Small samples need confirmation.", ""])
    table(["Platform", "Suite", "Workload", "Metric", "Change", "Pairs"],
          [[r[0], r[1], r[2], r[3], f"{float(r[8]):+.1f}%", r[5]] for r in alerts])
    return "\n".join(out)


def main():
    if not __debug__:
        raise SystemExit("Do not use Python -O to verify benchmark data")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true", help="regenerate the CSV and Markdown tables")
    args = parser.parse_args()
    provenance()
    data = load()
    rows = list(measurements(data))
    assert len(rows) == 879
    requests = sum(len(row["samples_ns"]) for suites in data.values()
                   for api in suites["api"].values() for row in api["rows"] if row["name"] in SIDES)
    assert requests == 172800
    for path, text in [("comparison.csv", csv_text(rows)), ("measurements.md", tables(data, rows))]:
        dest = HERE / path
        if args.write:
            dest.write_bytes(text.encode())
        assert dest.read_bytes() == text.encode(), f"Regenerate {path} with --write"
    print(f"Verified {len(rows)} comparisons. {sum(bool(r[-2]) for r in rows)} slowdown signals.")


if __name__ == "__main__":
    main()
