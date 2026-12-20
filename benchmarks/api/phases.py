"""Locate loopback stalls at one or eight clients without changing the paired API runner."""
import argparse
from concurrent.futures import ThreadPoolExecutor
from functools import partial
from hashlib import sha256
import http.client
from itertools import permutations
import json
from pathlib import Path
import platform
import shutil
from statistics import median
import subprocess
from tempfile import TemporaryDirectory
from time import perf_counter_ns


PHASES = ("connect", "request", "headers", "body", "close")
ORDER = list(permutations(("before", "after", "control")))
ROUNDS = ORDER * 3
SAMPLES = 200


class TimedConnection(http.client.HTTPConnection):
    def connect(self):
        super().connect()
        self.connected = perf_counter_ns()


def request(port, expected):
    t0 = perf_counter_ns()
    client = TimedConnection("127.0.0.1", port, timeout=10)
    try:
        client.request("GET", "/health", None, {"Connection": "close", "Content-Type": "application/json"})
        sent = perf_counter_ns()
        response = client.getresponse()
        received = perf_counter_ns()
        payload = response.read()
        end = perf_counter_ns()
        if response.status != 200 or payload != expected:
            raise ValueError("Incorrect health response")
    finally:
        client.close()
    return [client.connected - t0, sent - client.connected, received - sent,
            end - received, perf_counter_ns() - end]


def measure(port, expected, clients):
    probe = partial(request, expected=expected)
    with ThreadPoolExecutor(clients) as pool:
        list(pool.map(probe, [port] * 16))
        t0 = perf_counter_ns()
        rows = list(pool.map(probe, [port] * SAMPLES))
        elapsed = perf_counter_ns() - t0
    return dict(wall_ns=elapsed, samples_ns=rows)


def collect(before, after, dest, clients=1):
    # Offline summaries do not need the API runner's process metrics library.
    if __package__:
        from . import run as api
    else:
        import run as api

    dest.mkdir(parents=True, exist_ok=True)
    compilers = {"before": before.resolve(), "after": after.resolve()}
    versions = {k: subprocess.check_output([v, "--version"], text=True).strip() for k, v in compilers.items()}
    labels = ("before", "after", "control")
    with TemporaryDirectory() as tmp:
        work = Path(tmp)
        shutil.copytree(api.ROOT / "examples/vertice", work / "game")
        game = work / "game/api.kg"
        source = game.read_text(encoding="utf-8")
        if source.count("127.0.0.1:8080") != 1:
            raise ValueError("Unexpected listener")
        game.write_bytes(source.replace("127.0.0.1:8080", "127.0.0.1:0").encode())
        processes = {}
        for label, cli in compilers.items():
            binary = work / (label + api.EXT)
            subprocess.run([cli, "build", game, "-o", binary], check=True, timeout=240)
            processes[label] = [binary, *api.GRANTS]
        # Reuse the exact baseline executable in a fresh process. Each label
        # occupies each position equally often across all six permutations.
        processes["control"] = processes["before"]
        dataset = {label: [] for label in labels}
        for index, order in enumerate(ROUNDS):
            for position, label in enumerate(order):
                with api.start(processes[label], work) as (_, port, _):
                    api.season(port, work)
                    row = measure(port, api.HEALTH, clients)
                dataset[label].append(dict(round=index, position=position, **row))
        for label, rows in dataset.items():
            data = dict(system=platform.system(), machine=platform.machine(), label=label,
                        source_sha256=sha256(game.read_bytes()).hexdigest(),
                        binary_sha256=sha256(processes[label][0].read_bytes()).hexdigest(),
                        versions=versions, phases=PHASES, clients=clients, rows=rows)
            (dest / (label + ".json")).write_bytes((json.dumps(data, separators=(",", ":")) + "\n").encode())


def summarize(dest):
    summary = {}
    hashes = {}
    context = None
    for label in ("before", "after", "control"):
        data = json.loads((dest / (label + ".json")).read_bytes())
        if data["label"] != label or tuple(data["phases"]) != PHASES or len(data["rows"]) != len(ROUNDS):
            raise ValueError("Incomplete phase data")
        clients = data.get("clients", 1)  # Original single-client archives.
        if type(clients) is not int or clients not in (1, 8):
            raise ValueError("Invalid client count")
        metadata = [data[key] for key in ("system", "machine", "source_sha256", "versions")] + [clients]
        if context is not None and metadata != context:
            raise ValueError("Mixed phase data")
        context = metadata
        hashes[label] = data["binary_sha256"]
        times = []
        samples = []
        for i, row in enumerate(data["rows"]):
            if (row["round"], row["position"]) != (i, ROUNDS[i].index(label)):
                raise ValueError("Invalid order")
            batch = row["samples_ns"]
            if len(batch) != SAMPLES or any(len(r) != len(PHASES) or
                                           any(type(n) is not int or n < 0 for n in r) for r in batch):
                raise ValueError("Invalid duration")
            # Wall time covers the longest individual request and the
            # work of all requests distributed among at most N clients.
            wall = row["wall_ns"]
            lengths = [sum(sample) for sample in batch]
            if (type(wall) is not int or wall <= 0 or max(lengths) > wall or
                    sum(lengths) > clients * wall):
                raise ValueError("Invalid elapsed time")
            samples.extend(batch)
            times.append(row["wall_ns"])
        # This threshold is descriptive. The regular detector still uses
        # the original wall and p95 series in the separate API benchmark.
        slow = [sum(n >= 8_000_000 for n in series) for series in zip(*samples)]
        totals = [sum(series) for series in zip(*samples)]
        summary[label] = dict(wall_ns=times, median_wall_ms=median(times) / 1e6,
                              phase_total_ns=totals, phases_at_least_8ms=slow)
    if hashes["control"] != hashes["before"]:
        raise ValueError("Baseline control does not match")
    return summary


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path, nargs="?")
    parser.add_argument("candidate", type=Path, nargs="?")
    parser.add_argument("out", type=Path)
    parser.add_argument("--clients", choices=(1, 8), type=int, default=1)
    parser.add_argument("--summarize", action="store_true", help="read an existing output directory")
    args = parser.parse_args()
    if args.summarize:
        if args.baseline or args.candidate:
            parser.error("--summarize takes only an output directory")
    elif args.baseline and args.candidate:
        collect(args.baseline, args.candidate, args.out, args.clients)
    else:
        parser.error("provide baseline, candidate and output directory")
    print(json.dumps(summarize(args.out), indent=2))
