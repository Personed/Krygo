"""Check the paired regression policy independently of runner speed."""
import unittest

from regressions import compare


class RegressionPolicy(unittest.TestCase):
    def test_size_and_frequency_both_matter(self):
        base = [100] * 4
        self.assertIsNone(compare("run", base, [109, 109, 109, 109]))
        self.assertIsNone(compare("run", base, [90, 90, 160, 160]))
        self.assertIn("3/4 slower", compare("run", base, [99, 111, 112, 113]))

    def test_invalid_data_is_never_a_pass(self):
        for series in ([], [10], [0, 20], [-1, 22]):
            with self.assertRaises(ValueError):
                compare("request", [10, 20], series)

    def test_corrupt_clock_values_fail(self):
        for broken in (True, float('inf'), float('nan'), '5', None):
            with self.assertRaises(ValueError):
                compare('run', [1, 2], [1, broken])

    def test_http_joins_on_round_and_refuses_gaps_and_duplicates(self):
        from regressions import http_pairs

        rows = [dict(name=n, round=i, route='/health', clients=1)
                for n, i in [('before', 0), ('after', 1), ('before', 1), ('after', 0)]]
        before, after = http_pairs(rows, '/health', 1)
        self.assertEqual([r['round'] for r in after], [0, 1])
        self.assertEqual(before[1]['round'], after[1]['round'])
        for invalid in ([], rows[:-1], rows + [rows[0]], [rows[1], rows[2]]):
            with self.assertRaises(ValueError):
                http_pairs(invalid, '/health', 1)

    def test_bursts_check_wall_and_tail_and_require_matching_loads(self):
        import json
        from pathlib import Path
        from tempfile import TemporaryDirectory
        from regressions import analyze

        rows = []
        for route in ('/health', '/profile'):
            for clients in (1, 8, 32, 128):
                for name in ('before', 'after'):
                    slow = route == '/health' and name == 'after'
                    rows.append(dict(route=route, clients=clients, name=name, round=0,
                                     wall_ns=115 if slow and clients in (8, 32) else 100,
                                     p95_ns=120 if slow and clients == 32 else 100))
        with TemporaryDirectory() as temp:
            root = Path(temp)
            path = root / 'api.json'
            path.write_text(json.dumps(dict(rows=rows)))
            self.assertEqual(list(filter(None, analyze(root))), [
                '/health 8 clients wall_ns +15.0% (1/1 slower)',
                '/health 32 clients wall_ns +15.0% (1/1 slower)',
                '/health 32 clients p95_ns +20.0% (1/1 slower)',
            ])
            path.write_text(json.dumps(dict(rows=rows[:-1])))
            with self.assertRaises(ValueError):
                list(analyze(root))

    def test_missing_empty_and_mixed_archives(self):
        import json
        from pathlib import Path
        from tempfile import TemporaryDirectory
        from regressions import analyze

        with TemporaryDirectory() as temp:
            root = Path(temp)
            with self.assertRaises(ValueError):
                list(analyze(root))
            sample = root / 'samples.json'
            sample.write_text('{"rows":[]}')
            with self.assertRaises(ValueError):
                list(analyze(root))
            sample.write_text(json.dumps(dict(versions={}, rows=[dict(name='rust')])))
            with self.assertRaises(ValueError):
                list(analyze(root))
            row = dict(workload='edited', before=[100, 100], after=[114, 114])
            (root / 'edits.json').write_text(json.dumps(dict(rows=[row])))
            self.assertEqual(list(analyze(root)), ['large module edited +14.0% (2/2 slower)'])
            (root / 'edits.json').write_text(json.dumps(dict(rows=[row, row])))
            with self.assertRaises(ValueError):
                list(analyze(root))
