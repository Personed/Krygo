"""Compare two release compilers against identical inputs on a Linux host."""
import argparse
import json
import os
from pathlib import Path
import platform
import re
from statistics import median
import subprocess
import sys
from tempfile import TemporaryDirectory
from time import perf_counter_ns

from run import CASES, HERE, ROOT, check, environment, lap_data, measure

HOST = HERE / "host"
WORKLOADS = {**CASES, "utf8": "1275000"}
CC = os.environ.get("CC", "cc")


def compiler(repo):
    check(["cargo", "build", "--locked", "--offline", "--release",
           "--manifest-path", repo / "Cargo.toml", "--target-dir", repo / "target"])
    cli = repo / "target/release/krygo"
    revision = check(["git", "-C", repo, "rev-parse", "HEAD"]).stdout.strip()
    if check(["git", "-C", repo, "status", "--porcelain"]).stdout:
        revision += " (modified)"
    return cli, revision


def diagnostics(build, stdin, answer):
    """The counter and heap reporting never run inside a timed process."""
    binary = Path(build[-1]).with_suffix(".counted")
    env = dict(os.environ, CC=str(HOST / "count-cc.sh"), HOST_CC=CC)
    subprocess.run([*build[:-1], binary], env=env, check=True, timeout=150,
                   stdout=subprocess.DEVNULL)
    with stdin.open("rb") as stream:
        result = subprocess.run([binary], stdin=stream, check=True, text=True, timeout=150,
                                capture_output=True, env=dict(env, KRYGO_MEMORY_STATS="1"))
    heap = re.search(r"live=(\d+) peak=(\d+) collections=(\d+)", result.stderr)
    alloc = re.search(r"allocator calls=(\d+) requested=(\d+)", result.stderr)
    if not heap or not alloc or int(heap[1]) or result.stdout.strip() != answer:
        raise ValueError(f"Invalid diagnostic run for {binary.name}: {result}")
    return dict(live_bytes=int(heap[1]), peak_bytes=int(heap[2]), collections=int(heap[3]),
                calls=int(alloc[1]), requested_bytes=int(alloc[2]))


def compare(work, compilers, case, answer, samples):
    src = HOST / "utf8.kg" if case == "utf8" else HERE / case / "main.kg"
    stdin = work / "input"
    stdin.write_bytes(lap_data() if case == "laps" else b"")
    builds, rows = {}, {}
    for label, cli in compilers.items():
        check([cli, "test", src, "--target", "host"])
        builds[label] = [cli, "build", src, "--target", "host", "-o", work / f"{case}-{label}"]
        rows[label] = dict(build_ns=[], run_ns=[], peak_kib=[])
    # Discard the first pass in each phase. Balance who starts each measured pair.
    order = list(compilers)
    for i in range(5):
        for label in order:
            cmd = builds[label]
            cmd[-1].unlink(missing_ok=True)
            start = perf_counter_ns()
            check(cmd)
            elapsed = perf_counter_ns() - start
            if i:
                rows[label]["build_ns"].append(elapsed)
        order.reverse()
    for i in range(samples + 1):
        for label in order:
            duration, rss = measure(case, label, [work / "measure", builds[label][-1]], answer, stdin)
            if i:
                rows[label]["run_ns"].append(duration)
                rows[label]["peak_kib"].append(rss)
        order.reverse()
    for label, cmd in builds.items():
        rows[label]["bytes"] = cmd[-1].stat().st_size
        rows[label].update(diagnostics(cmd, stdin, answer))
    return dict(workload=case, expected=answer, **rows)


def table(data):
    env = data["environment"]
    lines = ["# C11 backend comparison", "",
             f"Baseline `{data['baseline']}`",
             "", f"Candidate `{env['revision']}`", "",
             f"{env['cpu']} · Linux {env['kernel']} · {env['cpus']} available CPU(s) · {env['utc']}",
             "", f"{data['cc']} · {data['rustc']} · {data['python']}", "",
             f"Median of {data['samples']} fresh processes per compiler. "
             "Each row uses the same source and input with `--target host`. "
             "Build times are medians of four fresh outputs. Lower times are better.", "",
             "MAD is the median absolute deviation of process times.", "",
             "| Case | Before ms | After ms | Speedup | MAD ms | Build ms | Binary bytes |",
             "| --- | ---: | ---: | ---: | ---: | ---: | ---: |"]
    memory = ["", "## Separate allocation runs", "",
              "Counts cover calls to malloc, calloc and realloc from generated code. "
              "Requested bytes are cumulative. Peak bytes refer to the managed heap. "
              "Both compilers finished with zero live managed bytes.", "",
              "| Case | Calls | Requested bytes | Peak bytes | Collections |",
              "| --- | ---: | ---: | ---: | ---: |"]
    for row in data["rows"]:
        a, b = row["before"], row["after"]
        before, after = (median(r["run_ns"]) / 1e6 for r in (a, b))
        build_a, build_b = (median(r["build_ns"]) / 1e6 for r in (a, b))
        mad_a = median(abs(t / 1e6 - before) for t in a["run_ns"])
        mad_b = median(abs(t / 1e6 - after) for t in b["run_ns"])
        lines.append(f"| {row['workload']} | {before:.3f} | {after:.3f} | {before/after:.2f}× | "
                     f"{mad_a:.3f} → {mad_b:.3f} | {build_a:.2f} → {build_b:.2f} | {a['bytes']} → {b['bytes']} |")
        cells = [f"{a[k]:,} → {b[k]:,}" for k in ("calls", "requested_bytes", "peak_bytes", "collections")]
        memory.append(f"| {row['workload']} | " + " | ".join(cells) + " |")
    return "\n".join(lines + memory) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path, required=True, help="path to the older checkout")
    parser.add_argument("--samples", type=int, default=12)
    parser.add_argument("--out", type=Path, default=ROOT / "target/host-comparison")
    args = parser.parse_args()
    if platform.system() != "Linux" or platform.machine() != "x86_64":
        parser.error("use Linux x86-64 with a GNU-compatible linker")
    if args.samples < 2 or args.samples % 2:
        parser.error("use a positive even number of samples to balance execution order")
    if args.baseline.resolve() == ROOT:
        parser.error("point --baseline at a separate checkout")
    os.environ.pop("KRYGO_MEMORY_STATS", None)
    before, baseline = compiler(args.baseline.resolve())
    after, revision = compiler(ROOT)
    data = dict(environment=environment(), baseline=baseline, samples=args.samples, rows=[],
                cc=check([CC, "--version"]).stdout.splitlines()[0],
                rustc=check(["rustc", "-V"]).stdout.strip(),
                python=check([sys.executable, "-V"]).stdout.strip())
    if data["environment"]["revision"] != revision:
        raise ValueError("Working tree changed during setup")
    with TemporaryDirectory() as temp:
        work = Path(temp)
        check(["cc", "-O2", "-Wall", "-Werror", HERE / "measure.c", "-o", work / "measure"])
        for case, answer in WORKLOADS.items():
            print(f"Checking {case}", flush=True)
            data["rows"].append(compare(work, dict(before=before, after=after),
                                        case, answer, args.samples))
    args.out.mkdir(parents=True, exist_ok=True)
    report = table(data)
    print(report)
    (args.out / "summary.md").write_text(report, encoding="utf-8")
    (args.out / "samples.json").write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
