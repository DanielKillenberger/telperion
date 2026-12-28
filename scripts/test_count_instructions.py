"""Tests for the instruction count. Run: python3 -m unittest scripts/test_count_instructions.py"""

import sys
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))
import count_instructions


class WhereTheKernelRefuses(unittest.TestCase):
    def test_it_says_so_and_builds_nothing(self):
        with (mock.patch.object(count_instructions, "SYSCALL", -1),
              mock.patch.object(count_instructions.subprocess, "run") as run,
              self.assertRaises(SystemExit) as ended):
            count_instructions.instructions(Path("/bin/true"), "norway-spruce")
        self.assertIn("the kernel refused perf_event_open: Function not implemented", ended.exception.code)
        run.assert_not_called()


if __name__ == "__main__":
    unittest.main()
