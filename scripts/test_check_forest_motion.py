"""Run with the interpreter and dependencies of check-forest-motion.py."""

from pathlib import Path
from runpy import run_path
import unittest

import numpy as np

check = run_path(str(Path(__file__).with_name("check-forest-motion.py")))
check["cv"].setNumThreads(2)


class MotionTest(unittest.TestCase):
    def test_only_the_returning_part_counts(self):
        before = np.array([5, 5, 5, 5, 5], dtype=float)
        centre = np.array([8, 2, 8, 2, 8], dtype=float)
        after = np.array([5, 3, 7, 0, 9], dtype=float)
        np.testing.assert_array_equal(check["reversal"](before, centre, after), [3, 1, 1, 0, 0])

    def test_camera_translation_and_one_frame_pulse(self):
        # A pan across a textured wall should be quiet once followed.
        rng = np.random.default_rng(7)
        wall = rng.integers(45, 174, size=(320, 430, 3), dtype=np.uint8)
        pan = np.stack([wall[:, i:i + 420] for i in range(0, 9, 2)])
        pulse = pan.copy()
        pulse[2, 80:240, 90:330] += 60
        for name, _, _, limit in check["REGIONS"]:
            region = (name, 0, 0, limit)
            self.assertTrue(check["measure"](region, [pan]))
            self.assertFalse(check["measure"](region, [pan, pulse]))
        with self.assertRaisesRegex(ValueError, "repeated"):
            check["measure"](region, [pan, np.zeros_like(pan)])
        with self.assertRaisesRegex(ValueError, "insufficient"):
            check["measure"](region, [np.zeros_like(pan)])


if __name__ == "__main__":
    unittest.main()
