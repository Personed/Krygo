"""Check the four runs of PR 16, their hosted HTTP controls and the Linux supplements."""
import argparse
import csv
from collections import Counter
import hashlib
from importlib.util import module_from_spec, spec_from_file_location
import json
from pathlib import Path
from statistics import median

HERE = Path(__file__).resolve().parent
PREVIOUS = "6279e031013eae0ef01803f83adefe657fb88bdc"
PRIMARY = (50686344465, "5dc627fc021d05fa3e9189125dee16c3c31b3161", "8d1573809507038b6492637fea609d247887dcd8")
TRIAL = (50685580071, "3371a887c81a9ae956cfed9dc9710d44b4c34892", "feb7ac470b077eed7401328eb5e6196b19dfce59")
INITIAL = (50684587313, "a829882e0a8cf9b6b6f4d853e0dd47bbc0089399", "f334d65144823142ce26b0e6b080dbb4ba3693bc")
REPEAT = (50684959646, "1974bd49ce475718904a8f6a4dcd82a2ae9729cb", "9ca76068a4b0647babbd50c77c094f5a6e7e2f0c")

# Reuse the original candidate's fixture checks and calculations.
spec = spec_from_file_location("candidate", HERE.parent / "v1.1.0" / "verify.py")
v = module_from_spec(spec)
spec.loader.exec_module(v)


def read(path):
    return json.loads(path.read_bytes())


def archive(root, source, local):
    v.HERE = root
    v.RUN, v.HEAD, v.TEST_MERGE = source
    v.provenance(include_local=local)
    data = v.load(include_local=local)
    rows = list(v.measurements(data))
    assert len(rows) == (630 if local else 595)
    return data, rows


def delta(a, b):
    return f"{median(b)/median(a)-1:+.1%}"


def before_after(a, b, scale=1e6):
    return f"{median(a)/scale:,.3f} → {median(b)/scale:,.3f} ({delta(a, b)})"


def trends(first, second):
    # Normalize to each runner's own v1.0.2 measurements. Never pool wall
    # times from the separate machines into a single median.
    with (HERE.parent / "v1.1.0" / "comparison.csv").open(encoding="utf-8") as file:
        original = list(csv.reader(file))[1:]
    indexes = [{tuple(row[:4]): float(row[8]) for row in rows} for rows in (original, first, second)]
    out = ["## Changes across three paired runs", "",
           "Read each cell from left to right. The first value comes from the [previous PR results](../v1.1.0/README.md). "
           "The next two show the [initial optimization](initial/comparison.csv) and the [final compiler](comparison.csv). "
           "All three percentages compare each candidate with v1.0.2 on the same runner. Negative times are faster. "
           "Different runs used different machines.", "",
           "| Measurement | Linux x86-64 | Windows x86-64 | macOS ARM64 |",
           "| --- | ---: | ---: | ---: |"]
    for label, suite, case, metric in [
        ("Clean compiler build", "rebuild", "compiler", "build"),
        ("Compiler bytes", "rebuild", "compiler", "size"),
        ("Cold cache", "tools", "cold", "process"),
        ("Public rename", "tools", "interface", "process"),
        ("Edit a leaf", "tools", "edited", "process"),
        ("Edit the root in memory", "tools", "buffer", "process"),
        ("Edit a large module", "edits", "edited", "process"),
        ("Build strings · Rust", "rust", "strings", "build"),
        ("Build list · Rust repeat", "repeat", "list", "build"),
        ("Health p95 · 1 client", "api", "/health x1", "p95"),
        ("Health p95 · 8 clients", "api", "/health x8", "p95"),
    ]:
        cells = []
        for system in v.SYSTEMS:
            key = (system, suite, case, metric)
            cells.append(" → ".join("0.0%" if abs(index[key]) < 0.05 else f"{index[key]:+.1f}%" for index in indexes))
        out.append("| " + " | ".join([label, *cells]) + " |")
    return out


def supplement(base, revision):
    folder = base / "supplement"
    files = read(folder / "checksums.json")
    assert set(files) == {"rebuild.json", "pr-tools.json", "pr-edits.json", *(f"http-{i}.json" for i in range(1, 5))}
    for name, digest in files.items():
        assert hashlib.sha256((folder / name).read_bytes()).hexdigest() == digest
    builds = read(folder / "rebuild.json")
    tools = read(folder / "pr-tools.json")
    edits = read(folder / "pr-edits.json")
    assert builds["system"] == edits["system"] == "Linux"
    assert builds["machine"] == edits["machine"] == "x86_64"
    assert tools["fixture_sha256"] == read(base / "linux/tools/samples.json")["fixture_sha256"]
    assert edits["module_sha256"] == read(base / "linux/edits.json")["module_sha256"]
    for side, commit in zip(v.SIDES, (PREVIOUS, revision[1])):
        assert builds[side]["revision"] == tools[side + "_revision"] == commit
        v.check_series(builds[side]["build_ns"], 4)
        v.check_series(builds[side]["sizes"], 4)
        old = side == "before"
        root = HERE.parent / "v1.1.0" if old else base
        for data, path in [(tools, "tools/samples.json"), (edits, "edits.json")]:
            assert data["cache_bytes"][side] == read(root / "linux" / path)["cache_bytes"]["after"]
    out = ["## Direct comparison with the previous PR revision", "",
           "Both versions ran on one Linux x86-64 host. The [clean build](supplement/rebuild.json) "
           "uses four alternating pairs after a warm-up. The [distributed project](supplement/pr-tools.json) "
           "uses 40 pairs and the [large module](supplement/pr-edits.json) uses 60. "
           "Times are medians from separate processes. This section uses the previous PR revision as its baseline.", "",
           f"| Workload | Pairs | 6279e03 → {revision[1][:7]} |",
           "| --- | ---: | ---: |",
           f"| Clean compiler build (s) | 4 | {before_after(*v.values(builds, 'build_ns'), 1e9)} |"]
    for label, data, count, cases in [
        ("24 packages", tools, 40, v.tools.EDIT_CASES),
        ("Large module", edits, 60, ("check", "unchanged", "edited")),
    ]:
        assert data["samples"] == count and tuple(r["workload"] for r in data["rows"]) == tuple(cases)
        a, b = (data["cache_bytes"][k] for k in v.SIDES)
        out.append(f"| {label} cache (bytes) | 1 | {a:,} → {b:,} ({b/a-1:+.1%}) |")
        for row in data["rows"]:
            a, b = v.values(row, None)
            v.check_series(a, count)
            v.check_series(b, count)
            out.append(f"| {label} · `{row['workload']}` (ms) | {count} | {before_after(a, b)} |")
    # Four files preserve the original sequence and reduce the size of each diff.
    parts = [read(folder / f"http-{i}.json") for i in range(1, 5)]
    api = parts[0].copy()
    for part in parts:
        for key in ("versions", "allocations", "system", "machine", "source_sha256"):
            assert part[key] == api[key]
    api["rows"] = [r for part in parts for r in part["rows"]]
    api["startups_ns"] = {k: [t for part in parts for t in part["startups_ns"][k]] for k in api["versions"]}
    v.validate_api(api, "Linux", "x86_64", local=True, rounds=16, count=500)
    return out, api


def metric_pairs(data, route, clients, metric):
    return [[r[metric] for r in side] for side in v.regressions.http_pairs(data["rows"], route, clients)]


def extended(root, system, data):
    sources = read(root / "confirmation/sources.json")
    manifest = read(root / "sources.json")
    assert sources.keys() == v.SYSTEMS.keys()
    item = sources[system]
    assert item["archive"] in manifest["archives"] and item["member"] == "confirmation/api.json"
    assert item["archive"] == manifest["files"][system + "/api.json"]["archive"]
    path = root / "confirmation" / system / "api.json"
    assert hashlib.sha256(path.read_bytes()).hexdigest() == item["sha256"]
    api = read(path)
    _, os_name, machine = v.SYSTEMS[system]
    v.validate_api(api, os_name, machine, rounds=12)
    assert api["versions"] == data[system]["api"]["versions"]
    return api


def confirmation(main, repeat, trial, local):
    out = ["## Checking HTTP latency and throughput", "",
           "Three separate 12-round measurements used 200 fresh connections per route and concurrency in each round. "
           "Each percentage compares the respective compiler against v1.0.2 on that runner. "
           "The [first measurement](repeat/confirmation/sources.json) preceded the small-response change. "
           "The [trial](trial/confirmation/sources.json) included TCP_NODELAY on Windows. "
           "The final version closes each plain connection after its last write and keeps default socket options. "
           "Raw elapsed times belong to different hosts. The last column counts the final pairs with slower "
           "wall time and slower p95, in that order.", "",
           "| Platform | Route × clients | Earlier wall / p95 | Trial wall / p95 | Final wall / p95 | Final p95 (ms) | Slower pairs out of 12 |",
           "| --- | --- | ---: | ---: | ---: | ---: | ---: |"]
    for system, (label, _, _) in v.SYSTEMS.items():
        prior = extended(HERE / "repeat", system, repeat)
        experiment = extended(HERE / "trial", system, trial)
        final = extended(HERE, system, main)
        for route in ("/health", "/profile"):
            for c in (1, 8):
                cells = []
                for api in (prior, experiment, final):
                    wall = metric_pairs(api, route, c, "wall_ns")
                    a, b = metric_pairs(api, route, c, "p95_ns")
                    cells.append(f"{delta(*wall)} / {delta(a, b)}")
                slower = [sum(y > x for x, y in zip(*pair)) for pair in (wall, (a, b))]
                out.append(f"| [{label}](confirmation/{system}/api.json) | {route} × {c} | {cells[0]} | {cells[1]} | {cells[2]} | "
                           f"{median(a)/1e6:.3f} → {median(b)/1e6:.3f} | {slower[0]} / {slower[1]} |")
    # With the same compiler on both sides, do not interpret the ratio as a
    # compiler change. The normal detector still sees exactly the same inputs.
    origin = read(HERE / "control/source.json")
    assert origin["member"] == "control/api.json"
    assert origin["archive"] == read(HERE / "sources.json")["files"]["windows/api.json"]["archive"]
    path = HERE / "control/api.json"
    assert hashlib.sha256(path.read_bytes()).hexdigest() == origin["sha256"]
    control = read(path)
    v.validate_api(control, "Windows", "AMD64", rounds=12, control=True)
    out.extend(["", "### Windows control", "",
                "The [same v1.0.2 compiler](control/api.json) produced both servers for this additional "
                "12-round run. The differences measure variability between two fresh builds and client sessions. "
                "They are excluded from all candidate comparisons.", "",
                "| Route × clients | Wall time (ms) | p95 (ms) |", "| --- | ---: | ---: |"])
    for route in ("/health", "/profile"):
        for clients in (1, 8):
            wall = metric_pairs(control, route, clients, "wall_ns")
            p95 = metric_pairs(control, route, clients, "p95_ns")
            out.append(f"| {route} × {clients} | {before_after(*wall)} | {before_after(*p95)} |")
    out.extend(["", "### Local Linux confirmation"])
    out.extend(["", "The separate Linux run used 16 rounds of 500 requests per case and skipped Go. "
                "Its [raw samples](supplement/) are split into four consecutive blocks. "
                "These rows use v1.0.2 as the baseline.", "",
                "| Local Linux | Wall time | p95 (ms) | Slower p95 pairs |", "| --- | ---: | ---: | ---: |"])
    for route in ("/health", "/profile"):
        for c in (1, 8):
            a, b = metric_pairs(local, route, c, "p95_ns")
            wall = metric_pairs(local, route, c, "wall_ns")
            out.append(f"| {route} × {c} | {delta(*wall)} | {before_after(a, b)} | "
                       f"{sum(y > x for x, y in zip(a, b))}/16 |")
    return out


def warnings(initial_local, final_local):
    out = ["## Regression detector", "",
           "The [unchanged rule](../../regressions.py) reports a median slowdown of at least 10% when at least "
           "75% of the pairs are slower. It covers CLI timings, generated program builds and execution, HTTP "
           "wall time and p95. Compiler build time, footprint and cache sizes are reported separately.", ""]

    def scan(root):
        return Counter(a.replace("1 clients", "1 client") for a in v.regressions.analyze(root) if a)

    def describe(label, alerts):
        out.append(f"- **{label}** " + (", ".join(f"`{a}`" for a in alerts.elements()) or "No warnings."))

    for run, root, data in [("Final", HERE, final_local), ("Windows socket trial and header change", HERE / "trial", None),
                            ("Initial", HERE / "initial", initial_local),
                            ("Repeat before the HTTP adjustment", HERE / "repeat", None)]:
        out.extend([f"### {run}", ""])
        for system, (label, _, _) in v.SYSTEMS.items():
            alerts = scan(root / system)
            if data and system == "linux":
                alerts.subtract(scan(root / "linux/local"))
                assert all(n >= 0 for n in alerts.values())
            describe(label, alerts)
            if (root / "confirmation").exists():
                describe(label + " 12-round HTTP", scan(root / "confirmation" / system))
        if root == HERE:
            describe("Windows control with v1.0.2 on both sides", scan(HERE / "control"))
        if data:
            describe("Local Linux, four rounds and edits", scan(root / "linux/local"))
            findings = Counter()
            for route in ("/health", "/profile"):
                for c in (1, 8):
                    for metric in ("wall_ns", "p95_ns"):
                        pair = metric_pairs(data, route, c, metric)
                        alert = v.regressions.compare(f"{route} × {c} {metric}", *pair)
                        if alert:
                            findings[alert] += 1
            describe("Local Linux, 16-round HTTP", findings)
        out.append("")
    return out[:-1]


def main():
    if not __debug__:
        raise RuntimeError("Verification requires assertions")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()
    initial, early = archive(HERE / "initial", INITIAL, True)
    repeat, second = archive(HERE / "repeat", REPEAT, False)
    trial, experiment = archive(HERE / "trial", TRIAL, False)
    primary, first = archive(HERE, PRIMARY, True)
    for system in v.SYSTEMS:
        a = read(HERE / "initial" / system / "build.json")
        b = read(HERE / "repeat" / system / "build.json")
        for key in ("sha256", "rustc", "platform", "version"):
            assert a[key] == b[key]
        for other in [initial, repeat, trial]:
            assert primary[system]["cache"] == other[system]["cache"]
            assert primary[system]["edits"]["cache_bytes"] == other[system]["edits"]["cache_bytes"]
        edited = primary[system]["edits"]["rows"][-1]
        assert all(b < a for a, b in zip(edited["before"], edited["after"]))
        assert primary[system]["cache"]["after"] == 22930
        assert primary[system]["edits"]["cache_bytes"]["after"] == 16318
        assert [median(primary[system]["api"]["allocations"][s]["/health"]) for s in v.SIDES] == [31, 17]
    _, initial_local = supplement(HERE / "initial", INITIAL)
    direct, local = supplement(HERE, PRIMARY)
    standard = v.tables(primary, first).split("## Slowdown checks")[0].rstrip()
    tables = "\n\n".join([
        "\n".join(trends(early, first)), "\n".join(direct), standard,
        "\n".join(confirmation(primary, repeat, trial, local)), "\n".join(warnings(initial_local, local)),
    ])
    path = HERE / "README.md"
    report = path.read_text(encoding="utf-8")
    start, end = "<!-- measurements -->", "<!-- /measurements -->"
    assert report.count(start) == report.count(end) == 1
    expected = report.split(start)[0] + start + "\n\n" + tables + "\n\n" + end + report.split(end)[1]
    for file, content in [(HERE / "comparison.csv", v.csv_text(first)),
                          (HERE / "trial/comparison.csv", v.csv_text(experiment)),
                          (HERE / "initial/comparison.csv", v.csv_text(early)),
                          (HERE / "repeat/comparison.csv", v.csv_text(second)), (path, expected)]:
        if args.write:
            file.write_bytes(content.encode())
        else:
            assert file.read_text(encoding="utf-8") == content, file
    print(f"Verified {len(first)+len(second)+len(early)+len(experiment)} comparisons, HTTP confirmations and direct PR pairs.")


if __name__ == "__main__":
    main()
