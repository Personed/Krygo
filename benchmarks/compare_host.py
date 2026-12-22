"""Compare two release compilers against identical inputs on the same host."""
import argparse
import hashlib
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

import compare_tools
import vertice
from run import CASES, HERE, ROOT, check, environment, lap_data, measure

HOST = HERE / "host"
HOST_CASES = {
    "utf8": "1275000", "list": "737130486", "map": "81995244",
    "strings": "6799862", "gc": "62040586285", "inspect": "368503818",
}
WORKLOADS = {**CASES, **HOST_CASES}
RUST_CASES = {**WORKLOADS, "vertice": vertice.TRANSCRIPT}
NATIVE_CASES = {name: CASES[name] for name in ("race", "fib", "primes")}
NATIVE_CASES["calls"] = "54000021000000"
EXT = ".exe" if os.name == "nt" else ""
CC = os.environ.get("CC", "gcc" if EXT else "cc")
LINUX_STATS = platform.system() == "Linux" and platform.machine() == "x86_64"


def compiler(repo):
    check(["cargo", "build", "--locked", "--offline", "--release",
           "--manifest-path", repo / "Cargo.toml", "--target-dir", repo / "target"])
    cli = repo / "target/release" / ("krygo" + EXT)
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
                                capture_output=True, env=dict(env, KRYGO_MEMORY_STATS="1", KRYGO_GC_STATS="1"))
    heap = re.search(r"live=(\d+) peak=(\d+) collections=(\d+)", result.stderr)
    alloc = re.search(r"allocator calls=(\d+) requested=(\d+)", result.stderr)
    if not heap or not alloc or int(heap[1]) or result.stdout.strip() != answer:
        raise ValueError(f"Invalid diagnostic run for {binary.name}: {result}")
    stats = dict(live_bytes=int(heap[1]), peak_bytes=int(heap[2]), collections=int(heap[3]),
                 calls=int(alloc[1]), requested_bytes=int(alloc[2]))
    # Older Krygo versions have no block cache and only report active bytes.
    gc = re.search(r"reused=(\d+) reserved_peak=(\d+) cached=(\d+)", result.stderr)
    if not gc and "krygo gc:" in result.stderr:
        raise ValueError(f"Malformed collector counters for {binary.name}: {result.stderr}")
    if gc:
        stats.update(reused=int(gc[1]), reserved_peak=int(gc[2]), cached=int(gc[3]))
        if stats["cached"] or not stats["peak_bytes"] <= stats["reserved_peak"] <= stats["peak_bytes"] + 131072:
            raise ValueError(f"Invalid collector counters for {binary.name}: {result.stderr}")
    return stats


def timed_run(work, binary, case, label, answer, stdin):
    if case == "vertice":
        # Read the complete UTF-8 transcript and validate it outside timing.
        cmd = [work / "measure", binary] if LINUX_STATS else [binary]
        with stdin.open("rb") as stream:
            start = perf_counter_ns()
            result = subprocess.run(cmd, stdin=stream, capture_output=True, check=True, timeout=150)
            elapsed = perf_counter_ns() - start
        rss = None
        if LINUX_STATS:
            elapsed, rss = map(int, result.stderr.split())
        output = result.stdout.decode("utf-8").replace("\r\n", "\n")
        if vertice.digest(output) != answer or elapsed <= 0 or (rss is not None and rss < 0):
            raise ValueError(f"Invalid championship output or timing for {label}")
        return elapsed, rss
    if LINUX_STATS:
        return measure(case, label, [work / "measure", binary], answer, stdin)
    with stdin.open("rb") as stream:
        start = perf_counter_ns()
        result = check([binary], stdin=stream)
        elapsed = perf_counter_ns() - start
    if result.stdout.strip() != answer or elapsed <= 0:
        raise ValueError(f"Invalid {case} measurement for {label}: {result}")
    return elapsed, None


def list_source(case, length):
    """Scale only the entry-point argument, keeping the original tests."""
    source = (HOST / f"{case}.kg").read_text(encoding="utf-8")
    if case not in ("list", "inspect") or source.count("record(4096)") != 1:
        raise ValueError("Unexpected list workload")
    return source.replace("record(4096)", f"record({length})")


def list_answers(length):
    # Compute the reference totals independently, outside the timed region.
    total = sum(60000 + i * 7919 % 60001 for i in range(length))
    penalties = sum(5 * (i % 13) for i in range(length))
    return {"inspect": str(total), "list": str(2 * total + penalties)}


def compare(work, compilers, case, answer, samples, build_samples, target="host", length=None):
    stdin = work / "input"
    if case == "vertice":
        src = ROOT / "examples/vertice/main.kg"
        stdin.write_bytes(vertice.championship())
    else:
        src = HOST / f"{case}.kg" if case in HOST_CASES else HERE / case / "main.kg"
        stdin.write_bytes(lap_data() if case == "laps" else b"")
    if length is not None:
        src = work / f"{case}.kg"
        src.write_text(list_source(case, length), encoding="utf-8")
    builds, rows = {}, {}
    for label, cli in compilers.items():
        check([cli, "test", src, "--target", target])
        builds[label] = [cli, "build", src, "--target", target, "-o", work / f"{case}-{label}{EXT}"]
        rows[label] = dict(build_ns=[], run_ns=[], peak_kib=[])
    # Discard the first pass in each phase. Balance who starts each measured pair.
    order = list(compilers)
    for i in range(build_samples + 1):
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
            duration, rss = timed_run(work, builds[label][-1], case, label, answer, stdin)
            if i:
                rows[label]["run_ns"].append(duration)
                if rss is not None:
                    rows[label]["peak_kib"].append(rss)
        order.reverse()
    for label, cmd in builds.items():
        rows[label]["bytes"] = cmd[-1].stat().st_size
        # Outside the timed region, identify programs whose generated images
        # are identical even when process startup and scheduling differ.
        rows[label]["sha256"] = hashlib.sha256(cmd[-1].read_bytes()).hexdigest()
        if LINUX_STATS and target == "host":
            rows[label].update(diagnostics(cmd, stdin, answer))
    return dict(workload=case, expected=answer, **rows)


def table(data):
    env = data["environment"]
    target = data.get("target", "host")
    title = {"native": "Native executable comparison", "host": "C11 backend comparison",
             "rust": "Default Rust backend comparison"}[target]
    if len(data["rows"]) == 1 and data["rows"][0]["workload"] == "vertice":
        title = "Vértice championship with Rust · 180 seasons and 720 races"
    if "list_length" in data:
        title += f" · {data['list_length']:,} entries"
    lines = [f"# {title}", "",
             f"Baseline `{data['baseline']}`",
             "", f"Candidate `{env['revision']}`", "",
             f"{env['cpu']} · {env['system']} {env['kernel']} · {env['cpus']} available CPU(s) · {env['utc']}",
             "", f"{data['cc']} · {data['rustc']} · {data['python']}", "",
             f"Median of {data['samples']} fresh processes per compiler. "
             f"Each row uses the same source and input with `--target {target}`. "
             f"Build times are medians of {data['build_samples']} fresh outputs. Lower times are better.", "",
             "MAD is the median absolute deviation of process times. "
             "Percentages show the change from the baseline. Negative values mean a reduction.", "",
             "| Case | Build ms | Build change | Binary bytes | Size change | Run ms | Speedup | MAD ms |",
             "| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"]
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
        lines.append(f"| {row['workload']} | {build_a:.2f} → {build_b:.2f} | {build_b/build_a-1:+.1%} | "
                     f"{a['bytes']} → {b['bytes']} | {b['bytes']/a['bytes']-1:+.1%} | "
                     f"{before:.3f} → {after:.3f} | {before/after:.2f}× | {mad_a:.3f} → {mad_b:.3f} |")
        if not data["linux_stats"]:
            continue
        cells = [f"{a[k]:,} → {b[k]:,}" for k in ("calls", "requested_bytes", "peak_bytes", "collections")]
        memory.append(f"| {row['workload']} | " + " | ".join(cells) + " |")
    if data["linux_stats"]:
        lines.extend(memory)
        if any("reused" in r["after"] for r in data["rows"]):
            lines.extend(["", "## Block reuse", "",
                          "The reserved peak includes cached blocks. An older compiler without a cache "
                          "uses its managed peak. Reuse counts refer to the candidate.", "",
                          "| Case | Reserved peak bytes | Blocks reused | Cached bytes at exit |",
                          "| --- | ---: | ---: | ---: |"])
            for row in data["rows"]:
                a, b = row["before"], row["after"]
                start = a.get("reserved_peak", a["peak_bytes"])
                lines.append(f"| {row['workload']} | {start:,} → {b['reserved_peak']:,} | "
                             f"{b['reused']:,} | {b['cached']:,} |")
    elif target == "rust":
        lines.extend(["", "Build time includes Rust code generation, rustc and linking. "
                      "Run time includes process startup. RSS samples are collected on Linux x86-64."])
    elif target == "native":
        lines.extend(["", "Native uses the local executable backend selected by each compiler. "
                      "Timing includes process creation. RSS samples are collected on Linux x86-64."])
    else:
        lines.extend(["", "Wall time includes process creation and output capture. "
                      "Allocation and RSS diagnostics are available on Linux x86-64."])
    return "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path, required=True, help="path to the older checkout")
    parser.add_argument("--skip-tools", action="store_true", help="only compare backends")
    parser.add_argument("--with-rust", action="store_true",
                        help="also compare the default Rust backend on the ten C11 inputs")
    parser.add_argument("--with-vertice", action="store_true",
                        help="time the Vértice terminal separately with the default Rust backend")
    parser.add_argument("--host-cases", nargs="+", choices=WORKLOADS,
                        help="only time selected C11 cases, writing directly to --out")
    parser.add_argument("--rust-cases", nargs="+", choices=RUST_CASES,
                        help="only time selected Rust cases, writing directly to --out")
    parser.add_argument("--large-lists", action="store_true",
                        help="separate Rust comparison of inspect and list on 2,097,152 entries")
    parser.add_argument("--samples", type=int, default=20)
    parser.add_argument("--build-samples", type=int, default=6)
    parser.add_argument("--out", type=Path, default=ROOT / "target/host-comparison")
    args = parser.parse_args()
    if any(n < 2 or n % 2 for n in [args.samples, args.build_samples]):
        parser.error("use a positive even number of samples to balance execution order")
    if args.host_cases and (args.large_lists or args.rust_cases or args.with_rust or args.with_vertice):
        parser.error("--host-cases selects a standalone C11 comparison")
    if args.large_lists and (args.with_rust or args.with_vertice or args.rust_cases):
        parser.error("--large-lists selects a standalone Rust comparison")
    if args.rust_cases and (args.with_rust or args.with_vertice):
        parser.error("--rust-cases selects a standalone Rust comparison")
    if args.baseline.resolve() == ROOT:
        parser.error("point --baseline at a separate checkout")
    os.environ.pop("KRYGO_MEMORY_STATS", None)
    os.environ.pop("KRYGO_GC_STATS", None)
    before, baseline = compiler(args.baseline.resolve())
    after, revision = compiler(ROOT)
    data = dict(environment=environment(), baseline=baseline, samples=args.samples,
                build_samples=args.build_samples,
                compiler_bytes={"before": before.stat().st_size, "after": after.stat().st_size},
                cc=check([CC, "--version"]).stdout.splitlines()[0],
                rustc=check(["rustc", "-V"]).stdout.strip(),
                python=check([sys.executable, "-V"]).stdout.strip())
    if data["environment"]["revision"] != revision:
        raise ValueError("Working tree changed during setup")
    with TemporaryDirectory() as temp:
        work = Path(temp)
        if LINUX_STATS:
            check(["cc", "-O2", "-Wall", "-Werror", HERE / "measure.c", "-o", work / "measure"])
        suites = [("host", WORKLOADS, args.out), ("native", NATIVE_CASES, args.out / "native")]
        length = 2 ** 21 if args.large_lists else None
        if length:
            data["list_length"] = length
            suites = [("rust", list_answers(length), args.out)]
        if args.host_cases:
            suites = [("host", {name: WORKLOADS[name] for name in args.host_cases}, args.out)]
        if args.rust_cases:
            suites = [("rust", {name: RUST_CASES[name] for name in args.rust_cases}, args.out)]
        if args.with_rust:
            suites.append(("rust", WORKLOADS, args.out / "rust"))
        if args.with_vertice:
            suites.append(("rust", {"vertice": vertice.TRANSCRIPT}, args.out / "vertice"))
        for target, cases, dest in suites:
            suite = dict(data, target=target, rows=[], linux_stats=LINUX_STATS and target == "host")
            for case, answer in cases.items():
                print(f"Checking {target} {case}", flush=True)
                suite["rows"].append(compare(work, dict(before=before, after=after),
                                             case, answer, args.samples, args.build_samples, target, length))
            dest.mkdir(parents=True, exist_ok=True)
            report = table(suite)
            print(report)
            (dest / "summary.md").write_text(report, encoding="utf-8")
            (dest / "samples.json").write_text(json.dumps(suite, indent=2) + "\n", encoding="utf-8")

        if not (args.skip_tools or args.host_cases or args.rust_cases or args.large_lists):
            print("Checking package and editor commands", flush=True)
            tools = compare_tools.compare(work, dict(before=before, after=after), data)
            dest = args.out / "tools"
            dest.mkdir(parents=True, exist_ok=True)
            report = compare_tools.table(tools)
            print(report)
            (dest / "summary.md").write_text(report, encoding="utf-8")
            (dest / "samples.json").write_text(json.dumps(tools, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
