"""Independent answers, measurement guards and report consistency."""
from pathlib import Path
import subprocess
import unittest
from unittest.mock import patch

import run


class Comparisons(unittest.TestCase):
    def test_scalar_answers(self):
        a, b = 0, 1
        for _ in range(31):
            a, b = b, a + b
        self.assertEqual(str(a), run.CASES["fib"])

        pace, points = 7, 0
        for i in range(2000000):
            pace = (37 * pace + i) % 1000003
            points += 1 + (pace < 500000) + (pace < 250000)
        self.assertEqual(str(points), run.CASES["race"])

        # Sieve instead of the trial division being timed.
        prime = bytearray([1]) * 1000001
        prime[:2] = b"\x00\x00"
        for i in range(2, 1001):
            if prime[i]:
                prime[i*i::i] = bytes(len(prime[i*i::i]))
        self.assertEqual(str(sum(prime)), run.CASES["primes"])

    def test_lap_input(self):
        header, *lines = run.lap_data().decode("utf-8").splitlines()
        self.assertEqual(int(header), 100000)
        self.assertEqual(len(lines), int(header))
        fields = (line.split(",") for line in lines)
        total = sum(int(ms) for track, ms in fields if track == "São Paulo" and int(ms) < 90000)
        self.assertEqual(str(total), run.CASES["laps"])

    def test_comparison_matrix(self):
        for case in run.CASES:
            labels = [label for label, _, _ in run.commands(run.HERE / case, Path("."))]
            required = {"Krygo native", "Krygo rust", "Rust", "C++", "Go", "Python", "Kotlin/JVM"}
            if case != "laps":
                required.update({"Krygo host", "Krygo wasm"})
            self.assertCountEqual(labels, required)

    def test_reject_wrong_results_and_invalid_measurements(self):
        for out, err in [("42\n", "10 5"), ("42\nextra", "10 5"), ("1", "0 5"), ("1", "10 -1")]:
            with self.subTest(out=out, err=err):
                result = subprocess.CompletedProcess([], 0, out, err)
                with patch.object(run, "check", return_value=result), self.assertRaises(ValueError):
                    run.measure("case", "tool", [], "1", Path(__file__))

    def test_report_uses_medians_and_marks_missing_values(self):
        env = dict(cpu="CPU", cpus=4, kernel="test", revision="test", utc="test")
        row = dict(workload="fib", name="Python", build_ns=[], bytes=None,
                   run_ns=[5000000, 3000000, 70000000], peak_kib=[0, 0, 100])
        report = run.table(dict(environment=env, samples=3, rows=[row], versions=[]))
        self.assertIn("| fib | Python | — | 5.000 | 2.000 | — | — |", report)
