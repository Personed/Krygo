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
