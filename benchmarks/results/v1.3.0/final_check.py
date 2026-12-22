"""Validate and report PR 18's post-optimization Actions measurements.

Use --collect with the actual downloaded artifact metadata and ZIPs (ID.json,
ID.zip), plus the measured PR head, test merge and run ID. Never mix runners'
samples or treat the identical-binary control as candidate data.
"""
import argparse
import json
from pathlib import Path
from statistics import median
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
        control = phases.summarize(root / "windows/phases")
        for label in ("after", "control"):
            for key, metric in (("wall_ns", "wall"), ("p95_ns", "p95")):
                rows.append(v.measure("windows", "socket-" + label, "/health x1", metric, "ms",
                                      [control["before"][key], control[label][key]],
                                      f"windows/phases/{label}.json"))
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
        f"Test merge: `{snapshot.merge}`. Stable baseline: `{BASE}`.",
        f"Validated {len(manifest['files'])} original report members; {len(rows)} comparisons. "
        "All measurements compare the two compilers on the same host. Negative timing changes are improvements. "
        "A warning needs at least 10% median slowdown and at least 75% slower pairs; a smaller difference is not proof of equivalence.",
        "", "| Workload | Linux x86-64 | Windows x86-64 | macOS ARM64 |",
        "| --- | ---: | ---: | ---: |",
    ]

    def cell(r):
        return f"{float(r[6]):.3f} → {float(r[7]):.3f} ({float(r[8]):+.1f}%)" + (" ⚠" if r[12] else "")

    for title, suite, case, metric in [
        ("Clean compiler build (ms)", "rebuild", "compiler", "build"),
        ("C11 rolling telemetry (ms)", "host", "gc", "process"),
        ("Vértice /health 1 client, wall, 12 pairs (ms)", "confirmation", "/health x1", "wall"),
        ("Vértice /health 1 client, p95, 12 pairs (ms)", "confirmation", "/health x1", "p95"),
        ("Persistent 8 clients p95 (ms)", "scale", "persistent-8", "p95_session"),
        ("Persistent 32 clients p95 (ms)", "scale", "persistent-32", "p95_session"),
    ]:
        lines.append("| " + title + " | " + " | ".join(cell(index[s, suite, case, metric]) for s in v.SYSTEMS) + " |")
    lines.extend(["", "## Focused confirmation", "",
                  "| Workload | Before → after | Slower pairs |",
                  "| --- | ---: | ---: |"])
    for title, key in [
        ("Linux C11 telemetry, independent 60 pairs", ("linux", "gc-repeat", "gc", "process")),
        ("Windows /health, balanced 12 pairs", ("windows", "balanced", "/health x1", "wall")),
        ("Windows /health, socket phases, candidate", ("windows", "socket-after", "/health x1", "wall")),
        ("Windows /health, identical baseline control", ("windows", "socket-control", "/health x1", "wall")),
    ]:
        r = index[key]
        lines.append(f"| {title} | {cell(r)} | {r[14]}/{r[5]} |")
    lines.extend(["", "The identical baseline control measures runner and TCP stack variation, not changes in Krygo. "
                  "No claim about a Windows-specific fix follows solely from the control or a Linux measurement.", "",
                  "## Warnings", ""])
    alerts = [r for r in rows if r[12] and r[1] != "socket-control"]
    if alerts:
        lines.extend(f"- {r[0]} / {r[1]} / {r[2]} / {r[3]}: {float(r[8]):+.1f}% ({r[14]}/{r[5]} slower)"
                     for r in alerts)
    else:
        lines.append("No series crossed the warning threshold.")
    lines.extend(["", "## Raw results and reproduction", "",
                  "[All comparisons](comparison.csv) · [Linux](linux.zip) · [Windows](windows.zip) · "
                  "[macOS](macos.zip) · [Source manifest](sources.json).", "",
                  "Run `python -X utf8 benchmarks/results/v1.3.0/final_check.py` to verify and regenerate in memory. "
                  "Pass `--write` to refresh these generated tables.", ""])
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
