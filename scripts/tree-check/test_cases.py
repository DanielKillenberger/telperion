"""The rules the MCP server shares, over the cases its own test runs too (workers/mcp/rules.test.ts)."""

import json
import math
import os
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import gap
import rules
import tries
import verdict


def row(case):
    low, high = case["bounds"]
    return case | {"bounds": (low, math.inf if high is None else high)}


class Cases(unittest.TestCase):
    def setUp(self):
        with open(HERE + "/cases.json") as f:
            self.cases = json.load(f)

    def each(self, kind):
        for case in self.cases[kind]:
            with self.subTest(kind, case=case.get("note", case)):
                yield case

    def test_points(self):
        for case in self.each("points"):
            self.assertEqual(tries.points(row(case["row"])), case["values"])

    def test_proven(self):
        for case in self.each("proven"):
            grown = {v: s for v, s in case["tried"] if s is not None}
            refused = {v for v, s in case["tried"] if s is None}
            got = tries.proven("/a/b", row(case["row"]), case["entry"], case["start"], grown, refused)
            self.assertEqual(got, (case["defect"], case["missing"]))

    def test_proposal(self):
        for case in self.each("proposal"):
            self.assertEqual(gap.proposal(case, dict.fromkeys(case["rows"])), case["missing"])

    def test_numbers(self):
        for case in self.each("beyond"):
            self.assertEqual([list(f) for f in rules.beyond(*case["args"])], case["found"])
        for case in self.each("specimens"):
            self.assertEqual([list(f) for f in rules.specimens(case["seeds"])], case["found"])

    def test_coded(self):
        for case in self.each("coded"):
            self.assertEqual(verdict.coded(case["found"], case["own"]), case["verdict"])


if __name__ == "__main__":
    unittest.main()
