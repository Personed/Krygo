"""Check the validity of the loopback phase samples without requiring a listener."""
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

from api import phases


class LaunchOrder(unittest.TestCase):
    def test_burst_finishes_warmup_before_snapshot_and_measures_every_request(self):
        from api.run import request_batch

        calls = []
        def probe(i):
            calls.append(i)
            return i
        rows, wall, start, end = request_batch(probe, 32, 200, lambda: len(calls))
        self.assertEqual((start, end), (16, 216))
        self.assertEqual(rows, list(range(200)))
        self.assertGreater(wall, 0)
        with self.assertRaises(ValueError):
            request_batch(probe, 32, 31, lambda: None)

    def test_every_position_and_directed_pair_is_balanced(self):
        from api.run import balanced_order
        from collections import Counter
        from itertools import permutations

        servers = ("before", "after", "rust", "node", "python", "go")
        rounds = [balanced_order(servers, i) for i in range(12)]
        for column in zip(*rounds):
            self.assertEqual(Counter(column), Counter({name: 2 for name in servers}))
        pairs = Counter(pair for row in rounds for pair in zip(row, row[1:]))
        self.assertEqual(pairs, Counter({pair: 2 for pair in permutations(servers, 2)}))
        with self.assertRaises(ValueError):
            balanced_order(servers[:-1], 0)


class PhaseSummary(unittest.TestCase):
    def setUp(self):
        tmp = TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        samples = patch.object(phases, "SAMPLES", 2)
        samples.start()
        self.addCleanup(samples.stop)
        for label in ("before", "after", "control"):
            rows = [dict(round=i, position=order.index(label), wall_ns=8_000_020,
                         samples_ns=[[1, 8_000_000, 3, 4, 1], [1, 1, 3, 2, 1]])
                    for i, order in enumerate(phases.ROUNDS)]
            data = dict(system="Windows", machine="AMD64", source_sha256="b" * 64,
                        versions={"before": "old", "after": "new"}, label=label,
                        binary_sha256=("a" if label == "after" else "f") * 64,
                        phases=phases.PHASES, rows=rows)
            (self.root / (label + ".json")).write_bytes(json.dumps(data).encode())

    def test_totals_and_threshold_boundary(self):
        for result in phases.summarize(self.root).values():
            self.assertEqual(result["phases_at_least_8ms"], [0, 18, 0, 0, 0])
            self.assertEqual(result["phase_total_ns"], [36, 144000018, 108, 108, 36])
            self.assertEqual(result["p95_ns"], [8_000_008] * 18)

    def test_matrix_matches_workload_and_checks_both_cpu_clocks(self):
        case = ("/profile", 32)
        for path in self.root.glob("*.json"):
            data = json.loads(path.read_bytes())
            data.update(route=case[0], clients=case[1], payload_sha256="c" * 64)
            for row in data["rows"]:
                row.update(client_cpu_ns=7000, server_cpu_ns=3000)
            path.write_bytes(json.dumps(data).encode())
        result = phases.summarize(self.root, case)
        self.assertEqual(result["after"]["server_cpu_ns"], [3000] * 18)
        self.assertEqual(result["control"]["client_cpu_ns"], [7000] * 18)
        for wrong in [("/health", 32), ("/profile", 128)]:
            with self.assertRaises(ValueError):
                phases.summarize(self.root, wrong)
        path = self.root / "after.json"
        raw = path.read_bytes()
        for change in [
            lambda d: d.update(payload_sha256="e" * 64),
            lambda d: d["rows"][0].pop("client_cpu_ns"),
            lambda d: d["rows"][1].update(server_cpu_ns=-1),
            lambda d: d["rows"][2].update(client_cpu_ns=True),
        ]:
            data = json.loads(raw)
            change(data)
            path.write_bytes(json.dumps(data).encode())
            with self.assertRaises(ValueError):
                phases.summarize(self.root, case)

    def test_parallel_samples_may_overlap_but_must_fit_wall_time(self):
        for path in self.root.glob("*.json"):
            data = json.loads(path.read_bytes())
            data["clients"] = 8
            for row in data["rows"]:
                row["wall_ns"] = 8_000_010
            path.write_bytes(json.dumps(data).encode())
        phases.summarize(self.root)
        path = self.root / "after.json"
        data = json.loads(path.read_bytes())
        data["rows"][0]["wall_ns"] = 8_000_008
        path.write_bytes(json.dumps(data).encode())
        with self.assertRaises(ValueError):
            phases.summarize(self.root)

    def test_refuse_inconsistent_samples(self):
        path = self.root / "control.json"
        raw = path.read_bytes()
        for change in [
            lambda d: d.update(clients=8),
            lambda d: d.update(clients=True),
            lambda d: d.update(binary_sha256="0" * 64),
            lambda d: d.update(source_sha256="0" * 64),
            lambda d: d["rows"].pop(),
            lambda d: d["rows"][0].update(position=0),
            lambda d: d["rows"][0].update(wall_ns=1),
            lambda d: d["rows"][0]["samples_ns"].pop(),
            lambda d: d["rows"][0]["samples_ns"][0].pop(),
        ]:
            data = json.loads(raw)
            change(data)
            path.write_bytes(json.dumps(data).encode())
            with self.assertRaises(ValueError):
                phases.summarize(self.root)
