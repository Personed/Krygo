"""Run large-project, runtime, trace and persistent HTTP comparisons on a PR."""
import argparse
from contextlib import ExitStack
import hashlib
import json
import os
from pathlib import Path
import platform
import re
from statistics import median
import subprocess
from tempfile import TemporaryDirectory
from time import perf_counter_ns

from compare_tools import PACKAGES, fixture, measure
from regressions import compare

EXT = ".exe" if os.name == "nt" else ""
LABELS = ("before", "after")


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def execute(*args, stdin=b"", timeout=120):
    proc = subprocess.run(args, input=stdin, capture_output=True, timeout=timeout)
    if proc.returncode:
        raise ValueError(f"{args}: {proc.returncode} {proc.stderr[-2000:]!r}")
    return proc


def build(work, compilers, name, source, *flags):
    path = work / (name + ".kg")
    path.write_bytes(source.encode())
    programs = {}
    for key, cli in compilers.items():
        binary = work / (name + "-" + key + EXT)
        execute(cli, "build", path, *flags, "-o", binary, timeout=360)
        programs[key] = binary
    return programs


def paired(data, case, sample, pairs=6):
    """Alternate the order, drop two warmups, repeat flagged workloads."""
    def run(count, warm):
        rows = {label: [] for label in LABELS}
        for i in range(count + warm):
            for label in (LABELS if i % 2 == 0 else LABELS[::-1]):
                obs = sample(label, i)
                if i >= warm:
                    rows[label].append(obs)
        results = []
        for metric in rows["before"][0]:
            series = {label: [r[metric] for r in points] for label, points in rows.items()}
            alert = compare(case + " " + metric, **series)
            results.append(dict(workload=case, metric=metric, warning=alert, **series))
        return results

    initial = run(pairs, 2)
    if any(row["warning"] for row in initial):
        for row, repeat in zip(initial, run(12, 0), strict=True):
            row["confirmation"] = repeat
            if row["warning"] and repeat["warning"]:
                print("::warning title=Krygo confirmation::" + repeat["warning"])
    for row in initial:
        a, b = (median(row[k]) for k in LABELS)
        print(case, row["metric"], a, b, f"{b/a-1:+.1%}", flush=True)
    data["rows"].extend(initial)


def project(work, compilers, data, count):
    name = f"project-{count}"
    root = work / name
    fixture(root)
    # Count one public wrapper per dependency and one main.
    helpers = count - PACKAGES - 1
    for i in range(PACKAGES):
        n = helpers // PACKAGES + int(i < helpers % PACKAGES)
        (root / f"team{i}/rules.kg").write_bytes("".join(
            f"pub fn score{j}(n: Int) -> Int {{ return n * {j+1} + {i} }}\n"
            for j in range(n)).encode())
    leaf = root / "team0/rules.kg"
    original = leaf.read_bytes()
    edited = original.replace(b"n * 1 +", b"n * 2 +", 1)
    caches = {k: work / f"{name}-{k}" for k in LABELS}
    data["projects"][name] = info = dict(cache_bytes={}, functions=count,
                                         module_sha256=sha(leaf))
    for label, cli in compilers.items():
        cache = caches[label]
        measure(cli, root, cache, "cold")
        size = sum(p.stat().st_size for p in cache.rglob("*") if p.is_file())
        if not size:
            raise ValueError("Empty compiler cache")
        info["cache_bytes"][label] = size

    def check(label, i):
        if case == "edited":
            leaf.write_bytes(original if i % 2 else edited)
        cache = None if case == "check" else caches[label]
        return {"elapsed_ns": measure(compilers[label], root, cache, case, partial=True)}

    for case in ("check", "unchanged", "edited"):
        paired(data, f"{name}-{case}", check)

    # Start each compiler once on the same graph. Alternate request order
    # while keeping each process's own sequence of previous edits identical.
    with ExitStack() as stack:
        servers = {}
        for label, cli in compilers.items():
            proc = stack.enter_context(subprocess.Popen([cli, "check-server"], cwd=root,
                stdin=subprocess.PIPE, stdout=subprocess.PIPE))
            stack.callback(proc.kill)
            servers[label] = proc

        def edit(label, i):
            proc = servers[label]
            leaf.write_bytes(edited if i % 2 else original)
            start = perf_counter_ns()
            proc.stdin.write(b"check\n")
            proc.stdin.flush()
            result = json.loads(proc.stdout.readline())
            elapsed = perf_counter_ns() - start
            if not result["ok"] or i and result["bodies"] != 1:
                raise ValueError(f"Unexpected {label} invalidation: {result}")
            return {"elapsed_ns": elapsed}

        paired(data, f"{name}-server-edit", edit, 12)
        for proc in servers.values():
            proc.stdin.close()
            if proc.wait(timeout=30):
                raise ValueError("Compiler server failed")


def heap(work, compilers, data):
    """Run untimed diagnostics independently of OS-specific allocation hooks."""
    from compare_host import HOST, HOST_CASES
    data["heap"] = {}
    for case, expected in HOST_CASES.items():
        row = data["heap"][case] = {}
        for key, cli in compilers.items():
            binary = work / (case + "-" + key + EXT)
            execute(cli, "build", HOST / f"{case}.kg", "--target", "host", "-o", binary)
            result = subprocess.run([binary], capture_output=True, timeout=120, check=True,
                                    env=dict(os.environ, KRYGO_GC_STATS="1", KRYGO_MEMORY_STATS="1"))
            stats = {name: int(value) for name, value in
                     re.findall(r"([a-z_]+)=(\d+)", result.stderr.decode("utf-8"))}
            if (result.stdout.strip() != expected.encode() or stats["live"] or stats["cached"] or
                    not 0 < stats["peak"] <= stats["reserved_peak"] <= stats["peak"] + 131072):
                raise ValueError(f"Inconsistent {key} heap for {case}: {stats}")
            if key == "after" and (stats["total_us"] < stats["max_us"] or stats["allocations"] < 1):
                raise ValueError(f"Invalid collector profile: {stats}")
            row[key] = stats


def runtime(work, compilers, data):
    programs = build(work, compilers, "text", """fn main() uses Console {
    let line = input()
    print(len(trim(line)))
}""", "--target", "host")
    payload = b" " + "🏁".encode() * 2_499_999 + b"   \n"

    def text(label, _):
        start = perf_counter_ns()
        result = execute(programs[label], stdin=payload)
        elapsed = perf_counter_ns() - start
        if result.stdout.strip() != b"2499999":
            raise ValueError("Invalid UTF-8 scalar count")
        return {"elapsed_ns": elapsed}

    paired(data, "utf8-10MB", text)
    drivers = build(work, compilers, "names", """fn label(i:Int)->String {
    return "Piloto 🏁 " + str(i)
}
fn main() uses Console {
    var names:List<String> = []
    var scores:List<Int> = []
    for i in 0..30000 {
        names = push(names, label(i))
        scores = push(scores, (i*19)%131)
    }
    var sum=0
    for i in 0..len(names) {
        sum=sum+len(names[i].unwrap_or(""))+scores[i].unwrap_or(0)
    }
    print(sum)
}""", "--target", "native")
    answer = sum(len(f"Piloto 🏁 {i}") + i * 19 % 131 for i in range(30000))

    def native(label, _):
        start = perf_counter_ns()
        result = execute(drivers[label])
        elapsed = perf_counter_ns() - start
        if result.stdout.strip() != str(answer).encode():
            raise ValueError(f"Invalid native list sum {result.stdout!r}")
        return {"elapsed_ns": elapsed}

    paired(data, "native-lists", native, 12)
    # 1.3 uses the C fallback, 1.4 emits machine code. Verify the same
    # application result on each run and measure build and execution apart.
    source = Path(__file__).parent / "host" / "map.kg"
    def ordered_maps(label, _):
        path = work / ("ordered-" + label + EXT)
        path.unlink(missing_ok=True)
        start = perf_counter_ns()
        execute(compilers[label], "build", source, "--target", "native", "-o", path)
        compiled = perf_counter_ns()
        result = execute(path)
        end = perf_counter_ns()
        if result.stdout.strip() != b"81995244":
            raise ValueError("Incorrect ordered map snapshot or total")
        return {"build_ns": compiled-start, "run_ns": end-compiled}
    paired(data, "native-maps", ordered_maps)


def replay(work, compilers, data, n):
    log = work / f"{n}.ktr"
    log.write_bytes(b"krygo-trace 1\n" + b"out\t78\n" * n + b"end\t\n")
    expected = b"x\n" * n
    programs = build(work, compilers, f"events{n}",
                     'fn main() uses Console { for i in 0..%d { print("x") } }' % n,
                     "--target", "host", "--with-replay")

    def trace(label, _):
        start = perf_counter_ns()
        valid = execute(compilers[label], "trace", "verify", log)
        middle = perf_counter_ns()
        run = execute(programs[label], "--replay", log)
        end = perf_counter_ns()
        if (f"{n} events".encode() not in valid.stdout or run.stdout != expected or
                f"replay verified ({n} events)".encode() not in run.stderr):
            raise ValueError("Incomplete trace verification or replay")
        return dict(verify_ns=middle-start, replay_ns=end-middle)

    paired(data, f"events-{n}", trace, 4)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("baseline", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--only", choices=["projects", "runtime", "replay", "http"])
    args = parser.parse_args()
    compilers = dict(before=args.baseline.resolve(), after=args.candidate.resolve())
    data = dict(system=platform.system(), machine=platform.machine(), projects={}, rows=[],
                compilers={k: dict(version=execute(p, "--version").stdout.decode().strip(),
                                   sha256=sha(p)) for k, p in compilers.items()})
    args.out.parent.mkdir(exist_ok=True, parents=True)
    with TemporaryDirectory() as directory:
        work = Path(directory)
        if args.only in (None, "projects"):
            for n in (10_000, 50_000):
                project(work, compilers, data, n)
        if args.only in (None, "runtime"):
            runtime(work, compilers, data)
            heap(work, compilers, data)
        if args.only in (None, "replay"):
            for n in (100_000, 1_000_000):
                replay(work, compilers, data, n)
        if args.only in (None, "http"):
            from load_http import http
            http(work, compilers, data, build, paired)
    args.out.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
