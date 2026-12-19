"""Compare clean release builds of the compiler itself on a single host."""
import argparse
import json
import os
from pathlib import Path
import platform
from statistics import median
import subprocess
import sys
from tempfile import TemporaryDirectory
from time import perf_counter_ns


def output(*args):
    return subprocess.check_output(args, text=True).strip()


def measure(base, candidate):
    trees = {"before": base, "after": candidate}
    data = dict(cargo=output("cargo", "-V"), rustc=output("rustc", "-V"),
                system=platform.system(), machine=platform.machine(),
                cpus=len(os.sched_getaffinity(0)) if hasattr(os, "sched_getaffinity") else os.cpu_count())
    for label, tree in trees.items():
        if output("git", "-C", tree, "status", "--porcelain"):
            raise ValueError(f"Dirty checkout at {tree}")
        data[label] = dict(revision=output("git", "-C", tree, "rev-parse", "HEAD"), build_ns=[], sizes=[])
    order = list(trees)
    for i in range(5):
        for label in order:
            with TemporaryDirectory() as dest:
                command = ["cargo", "build", "--release", "--offline", "--locked", "--target-dir", dest]
                start = perf_counter_ns()
                subprocess.run(command, cwd=trees[label], check=True)
                elapsed = perf_counter_ns() - start
                cli = Path(dest) / "release" / ("krygo.exe" if os.name == "nt" else "krygo")
                if i:
                    data[label]["build_ns"].append(elapsed)
                    data[label]["sizes"].append(cli.stat().st_size)
        order.reverse()
    return data


def summary(data):
    a, b = (median(data[label]["build_ns"]) / 1e9 for label in ("before", "after"))
    return f"Median clean compiler build time was **{a:.2f} s → {b:.2f} s ({b/a-1:+.1%})**."


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("candidate", type=Path)
    args = parser.parse_args()
    result = measure(args.baseline, args.candidate)
    print(summary(result), file=sys.stderr)
    print(json.dumps(result, indent=2))
