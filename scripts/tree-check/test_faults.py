"""The ending of a fault, the word for a species, the page of gaps and the guard, without a tree."""

import json
import os
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import closer
import faults
from test_tree_check import write

HELD = {
    "wind": (".flow/specs/open/wind.md", '---\ntitle: "Twigs bend"\n---'),
    "hang": (".flow/specs/parked/hang.md", "title: Leaves hang"),
    "old": (".flow/specs/old.md", "title: Old"),
}
WIND = {"ending": "engine gap", "spec": "wind"}


def fault(n=1, **more):
    base = {"id": n, "round": 1, "by": "first judge", "letter": "T", "severity": "major", "text": "a pole"}
    return base | {"ending": None} | more


def entry(*said, name="Oak"):
    names = dict.fromkeys(("item", "scientific", "common"), name)
    return names | {"judged": True, "faults": list(said), "notes": []}


def word(*said):
    return faults.word(entry(*said), HELD, HERE)


class Endings(unittest.TestCase):
    def test_each_ending_asks_for_its_proof(self):
        for whole in (
            {"ending": "mended", "rows": {"/a/b": [0, 1]}},
            {"ending": "mended", "letter": "P", "card": "the whole crown"},
            WIND,
            {"ending": "defect", "report": "issue 9"},
            {"ending": "not a fault", "photograph": "rubric.md", "shows": "a straight trunk"},
        ):
            self.assertEqual(word(fault(**whole)), "at reach", whole)
            for field in set(whole) - {"ending", "letter"}:
                self.assertEqual(word(fault(**whole | {field: None})), "not finished", field)
        for poor in (
            {},
            {"ending": "mended", "rows": {"/a/b": [1, 1]}},
            {"ending": "engine gap", "spec": "old"},
            {"ending": "not a fault", "photograph": "gone.jpg", "shows": "x"},
            {"ending": "accepted"},
        ):
            self.assertEqual(word(fault(**poor)), "not finished", poor)

    def test_a_fault_named_twice_counts_once_and_comes_back_when_it_was_not_mended(self):
        mended, gap = fault(ending="mended", rows={"/a/b": [0, 1]}), fault(**WIND)
        self.assertEqual(word(mended, fault(2, same_as=1)), "at reach")
        self.assertEqual(word(mended, fault(2, same_as=1, round=2)), "not finished")
        again = fault(2, same_as=1, round=2, ending="mended", rows={"/a/b": [1, 2]})
        self.assertEqual(word(mended, again), "at reach")
        self.assertEqual(word(mended, again, fault(3, same_as=1, round=3)), "not finished")
        self.assertEqual(word(gap, fault(2, same_as=1, round=2)), "at reach")
        self.assertEqual(word(gap, fault(2, same_as=7)), "not finished")
        self.assertEqual(word(fault(same_as=2), fault(2, same_as=1)), "not finished")

    def test_one_page_of_gaps(self):
        first = [entry(name="Oak"), entry(fault(**WIND), fault(2, **WIND | {"spec": "hang"}), fault(3), name="Elm")]
        later = [entry(fault(**WIND), fault(2, same_as=1, letter="I"), name="Oak") | {"judged": False}]
        page = faults.gaps([("a", first), ("b", later)], HELD, "today")
        self.assertLess(page.index("## Twigs bend: 2"), page.index("## Leaves hang: 1"))
        self.assertIn("- Oak, major: a pole. Reads as another plant without it.", page)
        self.assertIn("- Elm, major: a pole.\n", page)
        self.assertEqual(page.count("Oak"), 1)


class Guard(unittest.TestCase):
    def test_the_judges_can_only_object_and_only_together(self):
        for first, second, said in (
            ("before", "before", "goes back"),
            ("before", "equal", "stays"),
            ("before", "after", "stays"),
            ("equal", "equal", "stays"),
            ("after", "after", "stays"),
            (None, "before", "not compared"),
        ):
            self.assertEqual(closer.outcome(first, second), said)

    def test_a_choice_is_read_by_the_side_each_judge_saw(self):
        with tempfile.TemporaryDirectory() as run:
            sides = {"first": {"A": "before", "B": "after"}, "second": {"B": "before", "A": "after"}}
            write(run + "/closer/key.json", {"bela": {"item": "oak", "marks": ["K4", "T9", "B2"]} | sides})
            write(run + "/answers/closer-first.0.txt", "bela 1 | B | x\nbela whole | K4 T9 B2 | A | x\n")
            for line, want in (
                ("K4 T9 | B", "goes back"),
                ("K4 T9 B2 | A", "stays"),
                ("K4 | B", "not compared"),
                ("K4 T9 B2 | before", "not compared"),
            ):
                write(run + "/answers/closer-second.0.txt", f"bela whole | {line} | x\n")
                closer.read(run)
                with open(run + "/closer/result.json") as f:
                    self.assertEqual(json.load(f)["oak"]["outcome"], want, line)


if __name__ == "__main__":
    unittest.main()
