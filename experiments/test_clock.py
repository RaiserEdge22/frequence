import unittest
from fractions import Fraction

from experiments.clock import Counter


class ClockTests(unittest.TestCase):
    def test_sliding_word_survives_deletion(self):
        for case in [Counter(5, 1, 1, 1), Counter(16, 2, 2, 8), Counter(20, 2, 4, 5)]:
            self.assertEqual(
                case.certify_deleted_triplets(), case.triplets * (case.span + 1) * (case.writes + 1)
            )

    def test_one_mark_is_not_enough(self):
        case = Counter(6, 1, 1, 1)
        # Two histories agree on charge, starting point and current boundary.
        a = case.word(1, 3, 0)
        b = case.word(0, 2, 1)
        self.assertEqual([i for i in range(6) if a[i] != b[i]], [3, 4])
        a = a[:4] + "0" + a[5:]
        b = b[:4] + "0" + b[5:]
        self.assertEqual(a[:3] + a[4:], b[:3] + b[4:])

    def test_locations_and_unknown_progress_do_not_change_exact_rate(self):
        case = Counter(16, 2, 2, 8)
        for x in range(case.triplets):
            for shift in range(case.writes + 1):
                p = case.one_bit_rate_by_count(x, [(b + shift) % 9 for b in range(16)])
                self.assertEqual(p, case.one_bit_rate())

    def test_large_case_and_missing_space(self):
        case = Counter(334, 117, 100, 106)
        self.assertEqual((case.phases, case.width, case.one_bit_rate()), (101, 8, Fraction(451, 501)))
        with self.assertRaises(ValueError):
            Counter(8, 1, 4, 4)


if __name__ == "__main__":
    unittest.main()
