"""Run the same checked workloads on one Linux x86-64 machine. No downloads."""
import argparse
import json
from pathlib import Path
import platform
from statistics import median
import subprocess
import sys
from tempfile import TemporaryDirectory
from time import perf_counter_ns

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
KRYGO = ROOT / "target/release/krygo"
CASES = {"race": "3499903", "fib": "1346269"}


def commands(src, work):
    for target in ("native", "host", "wasm", "rust"):
        binary = work / f"krygo-{target}"
        build = [KRYGO, "build", src / "main.kg", "--target", target, "-o", binary]
        cmd = ["node", ROOT / "support/wasm/run.cjs", binary] if target == "wasm" else [binary]
        yield f"Krygo {target}", build, cmd
    rust = work / "rust"
    yield "Rust", ["rustc", "--edition=2021", "-O", "-C", "strip=symbols",
                   src / "main.rs", "-o", rust], [rust]
    cpp = work / "cpp"
    yield "C++", ["g++", "-std=c++17", "-O3", "-s", src / "main.cpp", "-o", cpp], [cpp]
    go = work / "go-app"
    yield "Go", ["go", "build", "-trimpath", "-ldflags=-s -w", "-o", go, src / "main.go"], [go]
    yield "Python", None, [sys.executable, "-B", src / "main.py"]


def check(cmd):
    return subprocess.run(cmd, text=True, capture_output=True, check=True, timeout=150)


def benchmark(case, answer, work, samples):
    rows = []
    harness = work / "measure"
    programs = list(commands(HERE / case, work))
    for label, build, cmd in programs:
        times = []
        file = Path(cmd[-1])
        if build:
            for i in range(4):
                # Each tool writes a fresh executable. Let its own compiler and
                # standard library caches warm up before measuring three builds.
                file.unlink(missing_ok=True)
                start = perf_counter_ns()
                check(build)
                elapsed = perf_counter_ns() - start
                if i:
                    times.append(elapsed)
        rows.append(dict(workload=case, name=label, build_ns=times, run_ns=[], peak_kib=[],
                         bytes=file.stat().st_size if build else None, expected=answer))
    for i in range(samples + 1):
        # Rotate the first contender, discarding the first full pass.
        for j in range(len(programs)):
            index = (i + j) % len(programs)
            label, _, cmd = programs[index]
            result = check([harness, *cmd])
            if result.stdout.strip() != answer:
                raise ValueError(f"{case} {label} returned {result.stdout!r}, expected {answer}")
            duration, rss = map(int, result.stderr.strip().splitlines()[-1].split())
            if i:
                rows[index]["run_ns"].append(duration)
                rows[index]["peak_kib"].append(rss)
    return rows


def table(rows, samples, versions):
    lines = ["# Krygo compiler comparisons", "",
             f"Linux x86-64. Median of three builds and {samples} runs after warm-up. "
             "All runs checked the expected output. Time includes process startup.", "",
             "| Workload | Tool | Build ms | Run ms | Peak KiB | Output bytes |",
             "| --- | --- | ---: | ---: | ---: | ---: |"]
    for row in rows:
        build = f"{median(row['build_ns'])/1e6:.3f}" if row["build_ns"] else "—"
        runtime = median(row["run_ns"]) / 1e6
        rss = median(row["peak_kib"]) or "—"
        lines.append(f"| {row['workload']} | {row['name']} | {build} | {runtime:.3f} | "
                     f"{rss} | {row['bytes'] or '—'} |")
    lines += ["", "Zero peak RSS readings are unavailable. Wasm time and memory include Node.js. "
              "Sizes exclude external runtimes and shared libraries. Python runs from source.", "",
              "## Tool versions", ""]
    return "\n".join(lines + [f"- {value}" for value in versions]) + "\n"


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--samples", type=int, default=7)
    parser.add_argument("--out", type=Path, default=ROOT / "target/benchmarks")
    args = parser.parse_args()
    if platform.system() != "Linux" or platform.machine() != "x86_64" or args.samples < 1:
        parser.error("use Linux x86-64 and at least one sample")
    versions = [check(c).stdout.splitlines()[0] for c in
                [[KRYGO, "--version"], ["rustc", "-V"], ["go", "version"],
                 ["g++", "--version"], [sys.executable, "--version"], ["node", "--version"]]]
    rows = []
    with TemporaryDirectory() as folder:
        work = Path(folder)
        check(["cc", "-O2", "-Wall", "-Werror", HERE / "measure.c", "-o", work / "measure"])
        for case, answer in CASES.items():
            rows.extend(benchmark(case, answer, work, args.samples))
    report = table(rows, args.samples, versions)
    print(report)
    args.out.mkdir(parents=True, exist_ok=True)
    (args.out / "summary.md").write_text(report, encoding="utf-8")
    (args.out / "samples.json").write_text(json.dumps(dict(versions=versions, rows=rows), indent=2)
                                          + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
