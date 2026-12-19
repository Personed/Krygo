"""Check the project fixture and the validity requirements for timing a cache hit."""
import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

import compare_tools as tools


class ProjectCommands(unittest.TestCase):
    def test_fixture_is_stable_across_roots(self):
        with TemporaryDirectory() as temp:
            one = Path(temp) / "first"
            two = Path(temp) / "second"
            self.assertEqual(tools.fixture(one), tools.fixture(two))
            self.assertEqual(len(list(one.rglob("lib.kg"))), tools.PACKAGES)
            self.assertEqual(len((one / "team0/rules.kg").read_bytes().splitlines()), tools.HELPERS)

    @patch.object(tools.subprocess, "run")
    def test_cache_and_output_are_verified(self, run):
        for case, ok, message in [("unchanged", True, "checked"), ("edited", True, "reused"),
                                  ("unchanged", False, "reused")]:
            run.return_value = subprocess.CompletedProcess([], 0, json.dumps({"ok": ok}).encode(),
                                                           f"incremental check: {message}".encode())
            with self.assertRaises(ValueError):
                tools.measure("krygo", Path("."), Path("cache"), case)
