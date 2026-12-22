"""Validate and report PR 18's post-optimization Actions measurements.

Use --collect with the actual downloaded artifact metadata and ZIPs (ID.json,
ID.zip), plus the measured PR head, test merge and run ID. Never mix runners'
samples or treat the identical-binary control as candidate data.
"""
import argparse
import json
from pathlib import Path
from tempfile import TemporaryDirectory

from collect import BASE, HERE, Snapshot, package
import verify as v
from api import phases

OUT = HERE / "final-check"


def render(snapshot):
    with TemporaryDirectory() as directory:
        root = Path(directory)
        manifest = v.unpack(root, snapshot, focused=True)
        data = v.load(root, snapshot)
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
        assert row["workload"] == "gc" and row["expected"] == v.host.WORKLOADS["gc"]
        for side in v.SIDES:
            sample = row[side]
            for key, count in (("run_ns", 60), ("build_ns", 6), ("peak_kib", 60)):
                v.check_series(sample[key], count)
            assert sample["live_bytes"] == sample["cached"] == 0
            assert 0 < sample["peak_bytes"] <= sample["reserved_peak"] <= sample["peak_bytes"] + 131072
        assert v.host.table(extra) == (root / "linux/gc-repeat/summary.md").read_text(encoding="utf-8")
        data["linux"]["gc-repeat"] = {"gc": row}
        rows = list(v.measurements(data))
        for system in v.SYSTEMS:
            rows.extend(v.scale(system, root))
        for clients, folder in ((1, "phases"), (8, "phases-8")):
            control = phases.summarize(root / "windows" / folder)
            for label in ("after", "control"):
                for key, metric in (("wall_ns", "wall"), ("p95_ns", "p95")):
                    rows.append(v.measure("windows", "socket-" + label, f"/health x{clients}", metric, "ms",
                                          [control["before"][key], control[label][key]],
                                          f"windows/{folder}/{label}.json"))
        for key in ("calls", "peak_bytes", "reserved_peak", "collections"):
            rows.append(v.measure("linux", "gc-repeat", "gc", key,
                                  "bytes" if key.endswith("_bytes") else "count",
                                  list(v.values(row, key)), "linux/gc-repeat/samples.json"))

    index = {(r[0], r[1], r[2], r[3]): r for r in rows}
    assert len(index) == len(rows)
    lines = [
        "# Krygo 1.3.0 vs 1.2.0 — optimization retest", "",
        f"[PR #18](https://github.com/Personed/Krygo/pull/18) · "
        f"[Actions run {snapshot.run}](https://github.com/Personed/Krygo/actions/runs/{snapshot.run}) · "
        f"[Measured head](https://github.com/Personed/Krygo/commit/{snapshot.head})", "",
        f"GitHub tested `{snapshot.merge}` against [v1.2.0](https://github.com/Personed/Krygo/commit/{BASE}). "
        f"The verifier checked {len(manifest['files'])} original files and produced "
        f"[{len(rows):,} comparisons](comparison.csv). Independent builds matched on all three platforms.", "",
        "Each cell gives the 1.2.0 and 1.3.0 medians from paired runs on the same machine. Lower times are better. "
        "For the monitored timings, ⚠ means a median slowdown of at least 10% with at least 75% of pairs slower. "
        "Smaller differences can still matter. Timings alone do not fail CI.", "",
        "Clean builds measure the compiler itself. The C11 rows distinguish building the telemetry program "
        "from running it. Vértice uses fresh connections with default settings on both versions. "
        "The [scale tests](../../../scale.md) compare four opt-in I/O workers in 1.3 with the serial 1.2 listener.",
        "", "| Workload | Linux x86-64 | Windows x86-64 | macOS ARM64 |",
        "| --- | ---: | ---: | ---: |",
    ]

    def cell(r):
        return f"{float(r[6]):.3f} → {float(r[7]):.3f} ({float(r[8]):+.1f}%)" + (" ⚠" if r[12] else "")

    for title, suite, case, metric in [
        ("Clean compiler build (ms)", "rebuild", "compiler", "build"),
        ("Check one edit in 50,000 functions (ms)", "scale", "project-50000-edited", "elapsed"),
        ("Native lists, 30,000 entries (ms)", "scale", "native-lists", "elapsed"),
        ("Verify one million events (ms)", "scale", "events-1000000", "verify"),
        ("C11 telemetry build (ms)", "host", "gc", "build"),
        ("C11 rolling telemetry (ms)", "host", "gc", "process"),
        ("Vértice /health 1 client, wall, 12 pairs (ms)", "confirmation", "/health x1", "wall"),
        ("Vértice /health 1 client, p95, 12 pairs (ms)", "confirmation", "/health x1", "p95"),
        ("Vértice /health 8 clients, p95, 12 pairs (ms)", "confirmation", "/health x8", "p95"),
        ("Vértice /profile 1 client, wall, 12 pairs (ms)", "confirmation", "/profile x1", "wall"),
        ("Persistent 1 client p95 (ms)", "scale", "persistent-1", "p95_session"),
        ("Persistent 8 clients p95 (ms)", "scale", "persistent-8", "p95_session"),
        ("Persistent 32 clients p95 (ms)", "scale", "persistent-32", "p95_session"),
        ("Streaming 32 clients p95 (ms)", "scale", "streams-32", "p95_session"),
    ]:
        lines.append("| " + title + " | " + " | ".join(cell(index[s, suite, case, metric]) for s in v.SYSTEMS) + " |")
    lines.extend(["", "Clean compiler builds use four pairs with alternating order and fresh target directories. "
                  "Krygo uses 16 codegen units on Linux and Windows. The Apple Silicon target uses six after "
                  "[three macOS warnings](../clean-build/README.md). On macOS the clean reference build runs "
                  "in a separate worktree outside the PR checkout. Compare each timing with its own baseline. "
                  "Runner capacity and load can differ between runs.",
                  "", "## Compiler size and C11 memory", "",
                  "| Bytes | Linux x86-64 | Windows x86-64 | macOS ARM64 |", "| --- | ---: | ---: | ---: |"])
    for title, suite, case, metric in [
        ("Compiler", "rebuild", "compiler", "size"),
        ("Telemetry managed peak", "scale-heap", "gc", "peak"),
        ("Telemetry reserved peak", "scale-heap", "gc", "reserved_peak"),
    ]:
        cells = []
        for system in v.SYSTEMS:
            r = index[system, suite, case, metric]
            cells.append(f"{float(r[6]):,.0f} → {float(r[7]):,.0f} ({float(r[8]):+.1f}%)")
        lines.append(f"| {title} | " + " | ".join(cells) + " |")
    lines.extend(["", "## Focused confirmation", "",
                  "| Workload | Median time in ms | Slower pairs |",
                  "| --- | ---: | ---: |"])
    for title, key in [
        ("Linux C11 telemetry, independent 60 pairs", ("linux", "gc-repeat", "gc", "process")),
        ("Windows /health, initial 4 pairs", ("windows", "api", "/health x1", "wall")),
        ("Windows /health, confirmation 12 pairs", ("windows", "confirmation", "/health x1", "wall")),
        ("Windows /health, balanced 12 pairs", ("windows", "balanced", "/health x1", "wall")),
        ("Windows /health, socket phases, candidate", ("windows", "socket-after", "/health x1", "wall")),
        ("Windows /health, identical baseline control", ("windows", "socket-control", "/health x1", "wall")),
        ("Windows /profile, confirmation 12 pairs", ("windows", "confirmation", "/profile x1", "wall")),
        ("Windows /profile, balanced 12 pairs", ("windows", "balanced", "/profile x1", "wall")),
        ("Windows /health, 8 clients, initial p95", ("windows", "api", "/health x8", "p95")),
        ("Windows /health, 8 clients, confirmation p95", ("windows", "confirmation", "/health x8", "p95")),
        ("Windows /health, 8 clients, balanced p95", ("windows", "balanced", "/health x8", "p95")),
        ("Windows /health, 8 clients, socket p95", ("windows", "socket-after", "/health x8", "p95")),
        ("Windows /health, 8 clients, control p95", ("windows", "socket-control", "/health x8", "p95")),
    ]:
        r = index[key]
        lines.append(f"| {title} | {cell(r)} | {r[14]}/{r[5]} |")
    lines.extend(["", "For each single-client Vértice measurement, the client opens 200 connections. "
                  "The socket experiment runs all six launch orders three times each. "
                  "Two launches run the identical 1.2.0 executable, exposing variation from the client, runner and TCP stack.",
                  "", "When interpreting Windows latency, compare the slower-pair counts and the identical-binary control "
                  "alongside the median. The socket control measures run-to-run variation and does not correct the candidate times. "
                  "The CSV also includes median absolute deviations for both versions.",
                  "", "## Warnings and repeat measurements", "",
                  "The table includes every flagged candidate timing. Each scale warning triggers a 12-pair retest. "
                  "Vértice runs four initial and twelve confirmation pairs. Windows also varies the order of the servers "
                  "at one and eight clients. The Linux telemetry repeat uses a second runner. "
                  "A dash means there is no matching repeat for that row.", ""])
    alerts = [r for r in rows if r[12] and r[1] != "socket-control"]
    if alerts:
        lines.extend(["| Platform | Suite | Workload | Metric | Change | Slower pairs | Repeat |",
                      "| --- | --- | --- | --- | ---: | ---: | ---: |"])
        for r in alerts:
            suite = {"scale": "scale-repeat", "api": "confirmation", "confirmation": "balanced",
                     "rust": "repeat", "host": "gc-repeat"}.get(r[1])
            repeat = index.get((r[0], suite, r[2], r[3]))
            result = "—"
            if repeat:
                result = f"{float(repeat[8]):+.1f}% ({repeat[14]}/{repeat[5]})" + (" ⚠" if repeat[12] else "")
            lines.append(f"| {v.SYSTEMS[r[0]][0]} | {r[1]} | {r[2]} | {r[3]} | "
                         f"{float(r[8]):+.1f}% | {r[14]}/{r[5]} | {result} |")
    else:
        lines.append("No series crossed the warning threshold.")
    lines.extend(["", "## Raw results and reproduction", "",
                  "[All comparisons](comparison.csv) · [Linux](linux.zip) · [Windows](windows.zip) · "
                  "[macOS](macos.zip) · [Source manifest](sources.json).", "",
                  "Run `python -X utf8 benchmarks/results/v1.3.0/final_check.py` to verify and regenerate in memory. "
                  "Pass `--write` to refresh these generated tables. The source manifest maps each archived file "
                  "to its original Actions artifact and digest.", "",
                  "Earlier comparisons cover the [initial candidate](../README.md), "
                  "[revised Windows scheduler](../follow-up/README.md) and "
                  "[16-unit build on all platforms](https://github.com/Personed/Krygo/blob/"
                  "1fe4e561346eb5004a2aa892dbc5865004e28925/benchmarks/results/v1.3.0/final-check/README.md). "
                  "Separate local diagnostics isolate "
                  "the [build profile](../profile-linux/README.md), [C11 collector](../collector-linux/README.md) "
                  "and [HTTP handlers](../http-linux/README.md).", ""])
    return {"comparison.csv": v.csv_text(rows), "README.md": "\n".join(lines)}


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
        snap = Snapshot(OUT, args.head, args.merge, args.run)
        package(args.collect, snap, focused=True)
    else:
        metadata = json.loads((OUT / "sources.json").read_bytes())
        snap = Snapshot(OUT, metadata["head"], metadata["merge"], metadata["run"])
    for name, content in render(snap).items():
        path = OUT / name
        raw = content.encode("utf-8")
        if args.write or args.collect:
            path.write_bytes(raw)
        assert path.read_bytes() == raw, name
    print(f"Verified optimization retest from run {snap.run}")


if __name__ == "__main__":
    main()
