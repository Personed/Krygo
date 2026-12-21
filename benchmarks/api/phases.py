"""Separate loopback delays from server CPU with an identical-binary control."""
import argparse
from hashlib import sha256
import http.client
from itertools import permutations
import json
from math import ceil
from pathlib import Path
import platform
import shutil
from statistics import median
import subprocess
from tempfile import TemporaryDirectory
from time import perf_counter_ns, process_time_ns, sleep

if __package__:
    from . import run as api
else:
    import run as api


PHASES = ("connect", "request", "headers", "body", "close")
ORDER = list(permutations(("before", "after", "control")))
ROUNDS = ORDER * 3
SAMPLES = 200
LEVELS = (1, 8, 32, 128)
MATRIX = [(route, clients) for route in ("/health", "/profile") for clients in LEVELS]


class TimedConnection(http.client.HTTPConnection):
    def connect(self):
        super().connect()
        self.connected = perf_counter_ns()


def request(port, route, expected):
    t0 = perf_counter_ns()
    client = TimedConnection("127.0.0.1", port, timeout=10)
    try:
        client.request("GET", route, None, {"Connection": "close", "Content-Type": "application/json"})
        sent = perf_counter_ns()
        response = client.getresponse()
        received = perf_counter_ns()
        payload = response.read()
        end = perf_counter_ns()
        if response.status != 200 or payload != expected:
            raise ValueError("Incorrect response for " + route)
    finally:
        client.close()
    return [client.connected - t0, sent - client.connected, received - sent,
            end - received, perf_counter_ns() - end]


def measure(port, route, expected, clients, server):
    def snapshot():
        if server is not None:
            cpu = server.cpu_times()
            return round((cpu.user + cpu.system) * 1e9), process_time_ns()

    rows, wall, before, after = api.request_batch(
        lambda _: request(port, route, expected), clients, SAMPLES, snapshot)
    result = dict(wall_ns=wall, samples_ns=rows)
    if server is not None:
        result.update(server_cpu_ns=after[0] - before[0], client_cpu_ns=after[1] - before[1])
    return result


def case_dir(dest, route, clients):
    return dest / f"{route[1:]}-{clients}"


def collect(before, after, dest, clients=1, matrix=False):
    if matrix:
        import psutil
    cases = MATRIX if matrix else [("/health", clients)]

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
        dataset = {case: {label: [] for label in labels} for case in cases}
        payloads = {"/health": api.HEALTH}
        # On macOS the preceding API comparisons and 54 additional servers
        # can exhaust kernel socket buffers (ENOBUFS). Pace every label alike,
        # outside all measured batches. A failed request still fails the run.
        pace = matrix and platform.system() == "Darwin"
        for index, order in enumerate(ROUNDS):
            for position, label in enumerate(order):
                if pace:
                    sleep(30 if index == position == 0 else 2)
                with api.start(processes[label], work) as (proc, port, _):
                    profile = api.season(port, work)
                    if profile != payloads.setdefault("/profile", profile):
                        raise ValueError("Inconsistent profiles")
                    server = psutil.Process(proc.pid) if matrix else None
                    for route, level in cases:
                        row = measure(port, route, payloads[route], level, server)
                        dataset[route, level][label].append(dict(round=index, position=position, **row))
        for (route, level), records in dataset.items():
            folder = case_dir(dest, route, level) if matrix else dest
            folder.mkdir(parents=True, exist_ok=True)
            for label, rows in records.items():
                data = dict(system=platform.system(), machine=platform.machine(), label=label,
                            source_sha256=sha256(game.read_bytes()).hexdigest(),
                            binary_sha256=sha256(processes[label][0].read_bytes()).hexdigest(),
                            payload_sha256=sha256(payloads[route]).hexdigest(), route=route,
                            versions=versions, phases=PHASES, clients=level, rows=rows)
                (folder / (label + ".json")).write_bytes((json.dumps(data, separators=(",", ":")) + "\n").encode())


def summarize(dest, case=None):
    summary = {}
    hashes = {}
    context = None
    for label in ("before", "after", "control"):
        data = json.loads((dest / (label + ".json")).read_bytes())
        if data["label"] != label or tuple(data["phases"]) != PHASES or len(data["rows"]) != len(ROUNDS):
            raise ValueError("Incomplete phase data")
        clients = data.get("clients", 1)  # Original single-client archives.
        if type(clients) is not int or clients not in LEVELS:
            raise ValueError("Invalid client count")
        route = data.get("route", "/health")
        if (route, clients) not in MATRIX or (case and case != (route, clients)):
            raise ValueError("Unexpected phase workload")
        if case and ("route" not in data or not data.get("payload_sha256")):
            raise ValueError("Missing response metadata")
        metadata = [data[key] for key in ("system", "machine", "source_sha256", "versions")]
        metadata.extend([clients, route, data.get("payload_sha256")])
        if context is not None and metadata != context:
            raise ValueError("Mixed phase data")
        context = metadata
        hashes[label] = data["binary_sha256"]
        times = []
        samples = []
        tails = []
        cpu = {"server_cpu_ns": [], "client_cpu_ns": []}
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
            # The regular API timer stops after read(), before client cleanup.
            tails.append(sorted(sum(r[:4]) for r in batch)[ceil(SAMPLES * 0.95) - 1])
            if case or any(key in row for key in cpu):
                for key, values in cpu.items():
                    if type(row.get(key)) is not int or row[key] < 0:
                        raise ValueError("Invalid CPU time")
                    values.append(row[key])
        # This threshold is descriptive. The regular detector still uses
        # the original wall and p95 series in the separate API benchmark.
        slow = [sum(n >= 8_000_000 for n in series) for series in zip(*samples)]
        totals = [sum(series) for series in zip(*samples)]
        if len(cpu["server_cpu_ns"]) not in (0, len(ROUNDS)):
            raise ValueError("Incomplete CPU times")
        summary[label] = dict(wall_ns=times, p95_ns=tails, median_wall_ms=median(times) / 1e6, **cpu,
                              phase_total_ns=totals, phases_at_least_8ms=slow)
    if hashes["control"] != hashes["before"]:
        raise ValueError("Baseline control does not match")
    return summary


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path, nargs="?")
    parser.add_argument("candidate", type=Path, nargs="?")
    parser.add_argument("out", type=Path)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--clients", choices=LEVELS, type=int, default=1)
    mode.add_argument("--matrix", action="store_true", help="both routes at all loads with process CPU times")
    parser.add_argument("--summarize", action="store_true", help="read an existing output directory")
    args = parser.parse_args()
    if args.summarize:
        if args.baseline or args.candidate:
            parser.error("--summarize takes only an output directory")
    elif args.baseline and args.candidate:
        collect(args.baseline, args.candidate, args.out, args.clients, args.matrix)
    else:
        parser.error("provide baseline, candidate and output directory")
    if args.matrix:
        for case in MATRIX:
            result = summarize(case_dir(args.out, *case), case)
            print(*case, "median wall (ms)", {k: round(v["median_wall_ms"], 3) for k, v in result.items()})
    else:
        print(json.dumps(summarize(args.out), indent=2))
