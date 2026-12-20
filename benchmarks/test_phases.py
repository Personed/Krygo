"""Check the validity of the loopback phase samples without requiring a listener."""
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

from api import phases


class LaunchOrder(unittest.TestCase):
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
