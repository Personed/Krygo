"""Checks for the portable runner and paired build reports."""
from pathlib import Path
import hashlib
import subprocess
import unittest
import sys
from unittest.mock import patch

import compare_host as host


class HostComparison(unittest.TestCase):
    def test_focused_rust_cases_include_the_same_championship(self):
        self.assertEqual(host.RUST_CASES, {**host.WORKLOADS, "vertice": host.vertice.TRANSCRIPT})
        self.assertNotIn("vertice", host.WORKLOADS)

    def test_focused_host_cases_reject_other_suite_options(self):
        for option in (["--rust-cases", "gc"], ["--large-lists"], ["--with-rust"], ["--with-vertice"]):
            argv = ["compare_host.py", "--baseline", ".", "--host-cases", "gc", *option]
            with patch.object(sys, "argv", argv), patch("sys.stderr"), self.assertRaises(SystemExit) as raised:
                host.main()
            self.assertEqual(raised.exception.code, 2)

    def test_championship_matches_fixed_180_seasons(self):
        data = host.vertice.championship()
        self.assertEqual(data.count(b"race "), 720)
        self.assertEqual(data.count(b"restart "), 180)
        self.assertTrue(data.endswith(b"end\n"))
        self.assertEqual(hashlib.sha256(data).hexdigest(),
                         "371df4b95475fc9f10856ede9f2e2c327a9fa3bbde24d041ee269779de9845a2")

    @patch.object(host, "LINUX_STATS", False)
    def test_championship_checks_the_full_transcript(self):
        answer = host.vertice.digest("Prêmio\nlast\n")
        args = (Path("."), Path("app"), "vertice", "before", answer, Path(__file__))
        with patch.object(host.subprocess, "run") as run:
            run.return_value = subprocess.CompletedProcess([], 0, "Prêmio\r\nlast\r\n".encode())
            self.assertIsNone(host.timed_run(*args)[1])
            run.return_value = subprocess.CompletedProcess([], 0, "Prêmio\n".encode())
            with self.assertRaises(ValueError):
                host.timed_run(*args)

    def test_native_checksums_and_comparison(self):
        n = 6_000_000
        self.assertEqual(str(3 * n * (n - 1) // 2 + 5 * n), host.NATIVE_CASES["calls"])
        self.assertEqual(set(host.NATIVE_CASES), {"race", "fib", "primes", "calls"})
        env = dict(revision="head", system="Darwin", kernel="test", cpu="arm64", cpus=2, utc="utc")
        report = host.table(dict(environment=env, baseline="main", samples=2, build_samples=2,
                                 cc="cc", rustc="rustc", python="py", rows=[],
                                 linux_stats=False, target="native"))
        self.assertIn("--target native", report)
        self.assertNotIn("allocation runs", report)

    def test_rust_report_distinguishes_build_and_process_times(self):
        env = dict(revision="head", system="Linux", kernel="test", cpu="x64", cpus=2, utc="utc")
        report = host.table(dict(environment=env, baseline="base", samples=20, build_samples=6,
                                 cc="cc", rustc="rustc", python="py", rows=[],
                                 linux_stats=False, target="rust"))
        self.assertIn("--target rust", report)
        self.assertIn("rustc and linking", report)
        self.assertNotIn("C11 backend", report)
        self.assertNotIn("allocation runs", report)

    def test_string_checksum(self):
        feed = "　 " + " → ".join(["São Paulo • 東京 • Nürburgring • Côte d’Azur 🚗"] * 4)
        names = ["Álex", "Zoë", "李", "Andre\u0301"]
        states = ["pit stop   ", "volta rápida　", "🏁 chegada  "]
        total = 0
        for i in range(80000):
            line = " | ".join([feed, names[i % 4], states[i % 3]]).strip()
            total += len(line) - len(feed)
            if "🏁" in line:
                total += len(line)
        self.assertEqual(str(total), host.WORKLOADS["strings"])

    def test_telemetry_checksum(self):
        def sample(i):
            return (i % 79, (i, i + 11, i + 23))

        window = [sample(i) for i in range(128)]
        total = 0
        for i in range(250000):
            window[i % 128] = sample(i + 128)
            if i % 4096 == 0:
                saved = window.copy()
            prior = saved[i * 23 % 128]
            total += window[i * 17 % 128][1][i % 3] + prior[1][2] + prior[0]
        self.assertEqual(str(total), host.WORKLOADS["gc"])

    def test_scaled_list_cases_keep_the_original_programs(self):
        for case, answer in host.list_answers(4096).items():
            self.assertEqual(answer, host.WORKLOADS[case])
            original = (host.HOST / f"{case}.kg").read_text(encoding="utf-8")
            self.assertEqual(host.list_source(case, 4096), original)
            scaled = host.list_source(case, 2**21)
            self.assertEqual(scaled.replace("record(2097152)", "record(4096)"), original)
        self.assertEqual(host.list_answers(0), {"list": "0", "inspect": "0"})

    def test_collection_checksums(self):
        laps = [60000 + (i * 7919) % 60001 for i in range(4096)]
        total = 2 * sum(laps) + 5 * sum(i % 13 for i in range(len(laps)))
        self.assertEqual(str(total), host.WORKLOADS["list"])
        self.assertEqual(str(sum(laps)), host.WORKLOADS["inspect"])

        scores = [0] * 1024
        for i in range(16384):
            scores[i * 727 % len(scores)] += 1 + i * 13 % 25
        active = sum((i + 1) * score for i, score in enumerate(scores) if i % 4)
        self.assertEqual(str(sum(scores) + active), host.WORKLOADS["map"])

    @patch.object(host.subprocess, "run")
    def test_collector_diagnostics(self, execute):
        base = ("krygo memory: live=0 peak=128 collections=3\n"
                "allocator calls=4 requested=192\n")

        def stats(extra):
            execute.return_value = subprocess.CompletedProcess([], 0, "42\n", base + extra)
            return host.diagnostics([Path("test")], Path(__file__), "42")

        self.assertNotIn("reserved_peak", stats(""))
        self.assertEqual(stats("krygo gc: reused=4 reserved_peak=192 cached=0")["reused"], 4)
        for peak, cached in [(127, 0), (128 + 131073, 0), (192, 1)]:
            with self.assertRaises(ValueError):
                stats(f"krygo gc: reused=4 reserved_peak={peak} cached={cached}")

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
