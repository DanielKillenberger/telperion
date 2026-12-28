"""Tests for the drawing gate's word on a failure. Run: python3 -m unittest scripts/test_gate.py"""

import contextlib
import io
import os
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gate

# What cargo and nextest print where an example does not compile, shortened.
BUILD = '''\
   Compiling telperion-core v0.2.0 (/telperion/crates/telperion-core)
error[E0433]: cannot find `math` in the crate root
  --> crates/telperion-core/examples/../src/pipeline/surface/paths.rs:7:12
   |
7  | use crate::math::Vec3;
   |            ^^^^ could not find `math` in the crate root

error: could not compile `telperion-core` (example "occupancy_audit") due to 1 previous error
warning: build failed, waiting for other jobs to finish...
error: command `cargo test --no-run --workspace` exited with code 101
'''
SILENT = "        FAIL [   0.4s] telperion-render headless::a_graphics_card_answers\nerror: test run failed\n"
PART = "rust-tune-pictures"


class WhatTheGateSaysFailed(unittest.TestCase):
    def drawn(self, *runs: tuple[int, str]) -> tuple[list[str], str]:
        """What failed and what was printed, when nextest's runs end like these in turn."""
        with tempfile.TemporaryDirectory() as folder:
            for n, (code, said) in enumerate(runs, 1):
                Path(folder, f"run.{n}").write_text(f"cat <<'SAID'\n{said}SAID\nexit {code}\n")
            fake = Path(folder, "nextest")
            fake.write_text(f'#!/bin/sh\ncd {folder}\necho >> runs\n. "./run.$(wc -l < runs)"\n')
            fake.chmod(0o755)
            printed = io.StringIO()
            with (mock.patch.multiple(gate, OWN=folder, REPORTS=folder, RECEIPTS=f"{folder}/receipts"),
                  mock.patch.dict(os.environ, CARGO_NEXTEST=str(fake)), contextlib.redirect_stdout(printed)):
                return gate.draw([PART], {}, {}), printed.getvalue()

    def test_a_failed_build_is_named_and_shown(self):
        for runs in ([(101, BUILD)], [(0, ""), (101, BUILD), (100, SILENT)], [(0, ""), (0, ""), (101, BUILD)]):
            with self.subTest(runs=len(runs)):
                failed, printed = self.drawn(*runs)
                self.assertEqual(failed, ['the build of telperion-core (example "occupancy_audit")'])
                last = printed[printed.rindex("gate: "):]
                self.assertIn("error[E0433]: cannot find `math`", last)
                self.assertIn("paths.rs:7:12", last)
                self.assertNotIn("could not compile", last)

    def test_a_silent_card_is_the_cards_fault(self):
        self.assertEqual(self.drawn((100, SILENT))[0], ["the graphics card, which did not answer"])
        self.assertEqual(self.drawn((0, ""), (100, SILENT), (100, SILENT))[0],
                         ["the graphics card, which stopped answering"])

    def test_any_other_end_is_neither(self):
        failed, _ = self.drawn((102, "error: failed to parse manifest\n"))
        self.assertEqual(failed, ["nextest, which ended with 102 before the card was asked"])

    def test_a_failed_test_fails_its_part(self):
        self.assertEqual(self.drawn((0, ""), (100, "error: test run failed\n"), (0, ""))[0], [PART])


if __name__ == "__main__":
    unittest.main()
