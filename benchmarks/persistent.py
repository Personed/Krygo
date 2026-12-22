"""Three-way comparison for the Windows keep-alive latency regression."""
import argparse
import asyncio
import itertools
import json
from pathlib import Path
import platform
from statistics import median
from tempfile import TemporaryDirectory

from load_http import CONFIG, SERVICE, burst, server
from regressions import compare
from scale import build, execute, sha

LABELS = ("stable", "previous", "candidate")
ORDERS = list(itertools.permutations(LABELS))
LEVELS = (1, 4, 8, 16, 32)
TURNS = 3


def measure(compilers, rounds):
    if rounds <= 0 or rounds % len(ORDERS):
        raise ValueError("Use complete six-round cycles")
    versions = {label: {"version": execute(cli, "--version").stdout.decode().strip(),
                        "sha256": sha(cli)} for label, cli in compilers.items()}
    data = dict(system=platform.system(), machine=platform.machine(), python=platform.python_version(),
                compilers=versions, pool=CONFIG, turns=TURNS, rounds=rounds, rows=[])
    with TemporaryDirectory() as folder, asyncio.Runner() as runner:
        binaries = build(Path(folder), compilers, "persistent", SERVICE)
        # A fresh process for every observation, as in scale.py. Both
        # candidates run with the same worker count, queue and idle limit.
        for clients in LEVELS:
            for index in range(-len(ORDERS), rounds):
                order = ORDERS[index % len(ORDERS)]
                for position, label in enumerate(order):
                    mode = "before" if label == "stable" else "after"
                    with server(binaries[label], mode, []) as (port, _):
                        result = runner.run(asyncio.wait_for(burst(port, None, False, clients, TURNS), 30))
                    if index >= 0:
                        data["rows"].append(dict(clients=clients, round=index, position=position,
                                                 label=label, **result))
    return data


def summarize(data):
    rounds = data["rounds"]
    if rounds <= 0 or rounds % len(ORDERS) or data["turns"] != TURNS or data["pool"] != CONFIG:
        raise ValueError("Unexpected persistent comparison settings")
    rows = iter(data["rows"])
    for clients in LEVELS:
        metrics = {metric: {name: [] for name in LABELS}
                   for metric in ("p95_session_ns", "ns_per_request")}
        for i in range(rounds):
            for position, label in enumerate(ORDERS[i % len(ORDERS)]):
                row = next(rows, None)
                if not row or (row["clients"], row["round"], row["position"], row["label"]) != (
                        clients, i, position, label):
                    raise ValueError("Missing or misordered persistent samples")
                for metric, series in metrics.items():
                    series[label].append(row[metric])
        for metric, series in metrics.items():
            for name in ("stable", "previous"):
                a, b = series[name], series["candidate"]
                alert = compare(f"{clients} clients {metric} vs {name}", a, b)
                yield dict(clients=clients, metric=metric, reference=name,
                           before_ns=median(a), after_ns=median(b),
                           delta_pct=(median(b)/median(a)-1)*100,
                           slower=sum(y > x for x, y in zip(a, b)), warning=alert)
    if next(rows, None) is not None:
        raise ValueError("Extra persistent samples")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for label in LABELS:
        parser.add_argument(label, type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--rounds", type=int, default=36)
    args = parser.parse_args()
    samples = measure({k: getattr(args, k).resolve() for k in LABELS}, args.rounds)
    samples["summary"] = list(summarize(samples))
    for result in samples["summary"]:
        print(result["clients"], result["metric"], "vs", result["reference"],
              f"{result['delta_pct']:+.1f}%", f"{result['slower']}/{args.rounds} slower")
        if result["warning"]:
            print("::warning title=Persistent connections::" + result["warning"])
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(json.dumps(samples, indent=2)+"\n", encoding="utf-8")
