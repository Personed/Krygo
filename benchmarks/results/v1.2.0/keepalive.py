"""Separate local experiment with one sequential client and verified TCP reuse."""
import argparse
from hashlib import sha256
from http.client import HTTPConnection
from itertools import permutations
import json
from pathlib import Path
import platform
import shutil
from statistics import median
import subprocess
import sys
from tempfile import TemporaryDirectory
from time import perf_counter_ns

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1]))
from api.run import EXT, GRANTS, HEALTH, ROOT, season, start

MODES = ("before", "after", "persistent")
ORDERS = list(permutations(MODES)) * 2
N = 200


def sample(port, route, expected, reuse):
    client = HTTPConnection("127.0.0.1", port, timeout=10)
    times = []
    try:
        for i in range(16 + N):
            prior = client.sock
            t0 = perf_counter_ns()
            client.request("GET", route, headers={"Connection": "keep-alive", "Content-Type": "application/json"})
            response = client.getresponse()
            body = response.read()
            elapsed = perf_counter_ns() - t0
            assert response.status == 200 and body == expected
            if reuse:
                assert client.sock is not None and (i == 0 or client.sock is prior)
            else:
                assert client.sock is None
            if i >= 16:
                times.append(elapsed)
    finally:
        client.close()
    return dict(route=route, payload_sha256=sha256(expected).hexdigest(), samples_ns=times,
                p95_ns=sorted(times)[189])


def collect(baseline, candidate):
    versions = [subprocess.check_output([cli, "--version"], text=True).strip() for cli in (baseline, candidate)]
    assert versions == ["krygo 1.1.0", "krygo 1.2.0"]
    results = dict(versions=versions, system=platform.system(), machine=platform.machine(),
                   compilers=[sha256(f.read_bytes()).hexdigest() for f in (baseline, candidate)],
                   rustc=subprocess.check_output(["rustc", "-V"], text=True).strip(),
                   python=platform.python_version(), sources={}, rows=[])
    with TemporaryDirectory() as folder:
        work = Path(folder)
        shutil.copytree(ROOT / "examples/vertice", work / "game")
        game = work / "game/api.kg"
        original = game.read_text(encoding="utf-8").replace("127.0.0.1:8080", "127.0.0.1:0")
        assert original.count("http::serve(") == 1
        for mode in MODES:
            text = original.replace("http::serve(", "http::serve_keep_alive(") if mode == "persistent" else original
            game.write_bytes(text.encode())
            results["sources"][mode] = sha256(game.read_bytes()).hexdigest()
            compiler = baseline if mode == "before" else candidate
            subprocess.run([compiler, "build", game, "-o", work / (mode + EXT)], check=True, timeout=180)
        for i, order in enumerate(ORDERS):
            for mode in order:
                with start([work / (mode + EXT), *GRANTS], work) as (_, port, _):
                    profile = season(port, work)
                    for route, payload in [("/health", HEALTH), ("/profile", profile)]:
                        row = sample(port, route, payload, mode == "persistent")
                        results["rows"].append(dict(round=i, mode=mode, **row))
    return results


def check(data):
    assert data["versions"] == ["krygo 1.1.0", "krygo 1.2.0"]
    src = (ROOT / "examples/vertice/api.kg").read_text(encoding="utf-8").replace("127.0.0.1:8080", "127.0.0.1:0")
    assert data["sources"]["before"] == data["sources"]["after"] == sha256(src.encode()).hexdigest()
    assert data["sources"]["persistent"] == sha256(src.replace("http::serve(", "http::serve_keep_alive(").encode()).hexdigest()
    expected = {"/health": sha256(HEALTH).hexdigest(),
                "/profile": "afa1152619f4b2f5a4c17278869706808ef01b2a3126872d106a2fbce2145994"}
    records = [(i, mode, route) for i, order in enumerate(ORDERS) for mode in order for route in expected]
    assert [(r["round"], r["mode"], r["route"]) for r in data["rows"]] == records
    for row in data["rows"]:
        assert row["payload_sha256"] == expected[row["route"]]
        ns = row["samples_ns"]
        assert len(ns) == N and all(type(n) is int and n > 0 for n in ns)
        assert sorted(ns)[189] == row["p95_ns"]
    return {route: [median(r["p95_ns"] for r in data["rows"] if r["mode"] == mode and r["route"] == route)
                    for mode in MODES] for route in expected}


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Enable assertions to run the experiment")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    result = collect(args.baseline.resolve(), args.candidate.resolve())
    print("Median p95 in ns", check(result))
    with args.output.open("x", encoding="utf-8", newline="\n") as f:
        json.dump(result, f, separators=(",", ":"))
        f.write("\n")
