"""Checks for the portable runner and paired build reports."""
from pathlib import Path
import subprocess
import unittest
from unittest.mock import patch

import compare_host as host


class HostComparison(unittest.TestCase):
    def test_collection_checksums(self):
        laps = [60000 + (i * 7919) % 60001 for i in range(4096)]
        total = 2 * sum(laps) + 5 * sum(i % 13 for i in range(len(laps)))
        self.assertEqual(str(total), host.WORKLOADS["list"])

        scores = [0] * 1024
        for i in range(16384):
            scores[i * 727 % len(scores)] += 1 + i * 13 % 25
        active = sum((i + 1) * score for i, score in enumerate(scores) if i % 4)
        self.assertEqual(str(sum(scores) + active), host.WORKLOADS["map"])

    @patch.object(host, "LINUX_STATS", False)
    def test_portable_run_requires_the_expected_answer(self):
        args = (Path("."), Path("app"), "race", "before", "42", Path(__file__))
        with patch.object(host, "check", return_value=subprocess.CompletedProcess([], 0, "41\n")):
            with self.assertRaises(ValueError):
                host.timed_run(*args)
        with patch.object(host, "check", return_value=subprocess.CompletedProcess([], 0, "42\n")):
            with patch.object(host, "perf_counter_ns", side_effect=[10, 37]):
                self.assertEqual(host.timed_run(*args), (27, None))

    def test_build_and_size_changes_are_relative_to_the_baseline(self):
        env = dict(revision="after", system="Windows", kernel="test", cpu="cpu", cpus=2, utc="utc")
        row = dict(workload="race",
                   before=dict(build_ns=[7000000, 9000000], bytes=100, run_ns=[3000000, 5000000]),
                   after=dict(build_ns=[5000000, 7000000], bytes=110, run_ns=[2000000, 2000000]))
        report = host.table(dict(environment=env, baseline="before", samples=2, build_samples=2,
                                 cc="cc", rustc="rustc", python="python", linux_stats=False, rows=[row]))
        self.assertIn("Windows test", report)
        self.assertIn("8.00 → 6.00 | -25.0% | 100 → 110 | +10.0%", report)
        self.assertIn("4.000 → 2.000 | 2.00×", report)
        self.assertNotIn("Separate allocation runs", report)
