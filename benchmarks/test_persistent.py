"""Validate paired Windows retests without opening sockets."""
from collections import Counter
import unittest

import persistent as probe


def fixture():
    rows = []
    # The candidate takes 20% longer than stable, and 25% less than
    # the previous revision, in every complete round.
    timings = {"stable": 100, "previous": 160, "candidate": 120}
    for clients in probe.LEVELS:
        for index, order in enumerate(probe.ORDERS):
            for position, name in enumerate(order):
                rows.append(dict(clients=clients, round=index, position=position, label=name,
                                 p95_session_ns=timings[name], ns_per_request=50))
    return dict(rounds=6, turns=3, pool=probe.CONFIG, rows=rows)


class PersistentComparison(unittest.TestCase):
    def test_order_and_references(self):
        data = fixture()
        for name in probe.LABELS:
            self.assertEqual(Counter(order.index(name) for order in probe.ORDERS), {0: 2, 1: 2, 2: 2})
        rows = list(probe.summarize(data))
        self.assertEqual(len(rows), 4 * len(probe.LEVELS))
        for row in rows:
            if row["metric"] == "ns_per_request":
                self.assertIsNone(row["warning"])
                self.assertEqual(row["delta_pct"], 0)
            elif row["reference"] == "stable":
                self.assertEqual(row["slower"], 6)
                self.assertAlmostEqual(row["delta_pct"], 20)
                self.assertIsNotNone(row["warning"])
            else:
                self.assertEqual(row["slower"], 0)
                self.assertAlmostEqual(row["delta_pct"], -25)
                self.assertIsNone(row["warning"])

    def test_reject_incomplete_or_invalid_series(self):
        for key, value in [("position", 1), ("label", "previous"), ("round", 1),
                           ("clients", 4), ("ns_per_request", 0), ("p95_session_ns", True)]:
            with self.subTest(key=key):
                data = fixture()
                data["rows"][0][key] = value
                with self.assertRaises(ValueError):
                    list(probe.summarize(data))
        for delta in (-1, 1):
            data = fixture()
            if delta < 0:
                data["rows"].pop()
            else:
                data["rows"].append(data["rows"][-1])
            with self.assertRaises(ValueError):
                list(probe.summarize(data))
        with self.assertRaises(ValueError):
            list(probe.summarize(dict(fixture(), rounds=5)))
