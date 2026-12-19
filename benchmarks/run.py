"""Run the same checked workloads on one Linux x86-64 machine. No downloads."""
import argparse
from datetime import datetime, timezone
import hashlib
import json
import os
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
CASES = {"race": "3499903", "fib": "1346269", "primes": "78498", "laps": "937487363"}


def lap_data():
    tracks = ("Monza", "São Paulo", "Suzuka", "Spa")
    rows = (f"{tracks[i % 4]},{60000 + (i * 7919) % 60001}\n" for i in range(100000))
    return ("100000\n" + "".join(rows)).encode("utf-8")


def targets(case):
    # Text and stdin require the managed runtime. On Linux, native then uses
    # the host backend, so repeating host would time the same code twice.
    if case == "laps":
        return ("native", "rust")
    return ("native", "host", "wasm", "rust")


def commands(src, work):
    for target in targets(src.name):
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
    jar = work / "kotlin.jar"
    yield "Kotlin/JVM", ["kotlinc", src / "main.kt", "-include-runtime", "-d", jar], [
        "java", "-jar", jar]
    yield "Python", None, [sys.executable, "-B", src / "main.py"]


def check(cmd, stdin=None):
    try:
        return subprocess.run(cmd, stdin=stdin, text=True, capture_output=True,
                              check=True, timeout=150)
    except subprocess.CalledProcessError as error:
        print(error.stdout, error.stderr, file=sys.stderr)
        raise


def measure(case, label, cmd, answer, input_file):
    with input_file.open("rb") as stream:
        result = check(cmd, stdin=stream)
    if result.stdout.strip() != answer:
        raise ValueError(f"{case} {label} returned {result.stdout!r}, expected {answer}")
    duration, rss = map(int, result.stderr.strip().splitlines()[-1].split())
    if duration <= 0 or rss < 0:
        raise ValueError(f"Invalid measurement for {case} {label}")
    return duration, rss


def benchmark(case, answer, work, samples):
    rows = []
    harness = work / "measure"
    input_file = work / "stdin"
    input_file.write_bytes(lap_data() if case == "laps" else b"")
    src = HERE / case
    for target in targets(case):
        check([KRYGO, "test", src / "main.kg", "--target", target])
    programs = list(commands(src, work))
    for label, build, cmd in programs:
        times = []
        file = Path(cmd[-1])
        if build:
            for i in range(4 if samples else 1):
                # Recreate the output, leaving global compiler caches alone.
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
            duration, rss = measure(case, label, [harness, *cmd], answer, input_file)
            if i:
                rows[index]["run_ns"].append(duration)
                rows[index]["peak_kib"].append(rss)
    return rows


def versions():
    tools = {
        "Krygo": [KRYGO, "--version"], "Rust": ["rustc", "-V"], "Go": ["go", "version"],
        "C": [os.environ.get("CC", "cc"), "--version"], "C++": ["g++", "--version"],
        "Python": [sys.executable, "--version"], "Node.js": ["node", "--version"],
        "Kotlin": ["kotlinc", "-version"], "JVM": ["java", "-version"],
    }
    result = []
    for label, command in tools.items():
        info = check(command)
        # Java and kotlinc normally print their versions on stderr.
        line = next(line for line in (info.stdout + info.stderr).splitlines()
                    if line and not line.startswith(("Picked up ", "WARNING:", "warning:")))
        result.append(f"{label} — {line.removeprefix('info: ')}")
    return result


def environment():
    cpu = platform.processor() or platform.machine()
    if platform.system() == "Linux":
        cpu_info = Path("/proc/cpuinfo").read_text().splitlines()
        cpu = next((line.split(":", 1)[1].strip() for line in cpu_info
                    if line.startswith("model name")), cpu)
    elif platform.system() == "Darwin":
        cpu = check(["sysctl", "-n", "machdep.cpu.brand_string"]).stdout.strip()
    cpus = len(os.sched_getaffinity(0)) if hasattr(os, "sched_getaffinity") else os.cpu_count()
    try:
        revision = check(["git", "-C", ROOT, "rev-parse", "HEAD"]).stdout.strip()
        if check(["git", "-C", ROOT, "status", "--porcelain"]).stdout:
            revision += " (modified)"
    except (FileNotFoundError, subprocess.CalledProcessError):
        revision = "unknown"
    return dict(revision=revision, utc=datetime.now(timezone.utc).isoformat(timespec="seconds"),
                cpu=cpu, cpus=cpus, system=platform.system(), kernel=platform.release(),
                laps_sha256=hashlib.sha256(lap_data()).hexdigest())


def table(data):
    env = data["environment"]
    lines = ["# Krygo compiler comparisons", "",
             f"Linux x86-64 {env['kernel']} · {env['cpu']} · {env['cpus']} available CPUs", "",
             f"Started {env['utc']} · revision `{env['revision']}`", "",
             f"Median of three builds and {data['samples']} fresh processes after warm-up. "
             "Run time includes startup. MAD is the median absolute deviation of run times. "
             "Every invocation produced the expected output.", "",
             "| Workload | Tool | Build ms | Run ms | MAD ms | Peak KiB | Output bytes |",
             "| --- | --- | ---: | ---: | ---: | ---: | ---: |"]
    for row in data["rows"]:
        build = f"{median(row['build_ns'])/1e6:.3f}" if row["build_ns"] else "—"
        runtime = median(row["run_ns"])
        mad = median(abs(value - runtime) for value in row["run_ns"])
        rss = median(row["peak_kib"]) or "—"
        lines.append(f"| {row['workload']} | {row['name']} | {build} | {runtime/1e6:.3f} | "
                     f"{mad/1e6:.3f} | {rss} | {row['bytes'] or '—'} |")
    lines += ["", "Krygo native emits direct ELF for the scalar cases and uses C11 for laps. "
              "Krygo rust is the default backend. Wasm includes Node.js. Kotlin includes JVM "
              "startup and JIT work. The JAR contains the Kotlin runtime, excluding the JVM. "
              "Python runs from source. Zero median peak RSS is shown as unavailable.", "",
              "## Tool versions", ""]
    return "\n".join(lines + [f"- {value}" for value in data["versions"]]) + "\n"


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--samples", type=int, default=9)
    parser.add_argument("--out", type=Path, default=ROOT / "target/benchmarks")
    parser.add_argument("--check-only", action="store_true",
                        help="run Krygo tests and check each program once without a report")
    args = parser.parse_args()
    if platform.system() != "Linux" or platform.machine() != "x86_64" or args.samples < 1:
        parser.error("use Linux x86-64 and at least one sample")
    data = dict(environment=environment(), versions=versions(), samples=args.samples, rows=[])
    with TemporaryDirectory() as folder:
        work = Path(folder)
        check(["cc", "-O2", "-Wall", "-Werror", HERE / "measure.c", "-o", work / "measure"])
        for case, answer in CASES.items():
            print(f"Checking {case} (expected {answer})", flush=True)
            rows = benchmark(case, answer, work, 0 if args.check_only else args.samples)
            data["rows"].extend(rows)
    print(f"Checked {len(data['rows'])} workload and tool combinations.")
    if args.check_only:
        return
    report = table(data)
    print(report)
    args.out.mkdir(parents=True, exist_ok=True)
    (args.out / "summary.md").write_text(report, encoding="utf-8")
    (args.out / "samples.json").write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
