"""python3 -m unittest discover -s scripts/tree-check: no model, no tree, no network."""

import json
import os
import sys
import tempfile
import unittest
import unittest.mock

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import bundle
import check
import faults
import rules
from answers import findings, read


class Findings(unittest.TestCase):
    def test_every_letter_of_the_rubric_is_read(self):
        with open(HERE + "/rubric.md") as f:
            brief = f.read()
        listed = brief.split("Name each fault by letter:\n")[1].split("\n\n")[0]
        letters = [line[0] for line in listed.splitlines()]
        self.assertEqual(len(letters), 18)
        for c in letters:
            severity = "later" if c == "X" else "minor"
            self.assertEqual(findings(f"{c}:{severity}:words"), [(c, severity, "words")])

    def test_several_findings_and_none(self):
        self.assertEqual(
            findings("K:major:forks too high ; R:minor:leaves alike; W:unsure:where"),
            [("K", "major", "forks too high"), ("R", "minor", "leaves alike"), ("W", "unsure", "where")],
        )
        for text in ("none", "None.", "", "-", " none | "):
            self.assertEqual(findings(text), [], text)

    def test_what_cannot_be_read_asks_a_person(self):
        for text in (
            "Q:major:unknown letter",
            "T:severe:unknown severity",
            "T:too straight",
            "the trunk is a pole",
        ):
            found = findings(text)
            self.assertEqual([f[:2] for f in found], [("?", "unsure")], text)
            self.assertIn(text, found[0][2])
            self.assertTrue(faults.severe("first judge", *found[0][:2]))
        self.assertEqual(len(findings("T:minor:a ; Q:major:b ; B:minor:c")), 3)

    def test_a_semicolon_in_the_words_loses_nothing(self):
        self.assertEqual(
            findings("T:minor:straight ; should lean"), [("T", "minor", "straight; should lean")]
        )


class Later(unittest.TestCase):
    def test_later_belongs_to_x_and_never_needs_an_ending(self):
        self.assertEqual(findings("X:later:no strips"), [("X", "later", "no strips")])
        self.assertFalse(faults.severe("first judge", "X", "later"))
        self.assertEqual(findings("B:later:smooth"), [("B", "unsure", "smooth")])
        self.assertEqual(findings("X:major:no strips"), [("X", "unsure", "no strips")])


def write(path, value):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        f.write(value if isinstance(value, str) else json.dumps(value))


PACK = {
    "scientific": "Arbor testis",
    "common": "test tree",
    "diagnostic": ["stands"],
    "facts": [
        {
            "what": what,
            "low": low,
            "high": high,
            "quote": f"{low} to {high} m",
            "url": f"https://{site}.org",
            "context": "",
        }
        for site in ("a", "b")
        for what, low, high in (("height_m", 8, 12), ("trunk_diameter_m", 0.2, 0.3))
    ],
}


def numbers(dbh=0.25, stems=1):
    seeds = [
        {
            "height_m": h,
            "crown_width_m": 6,
            "crown_base_m": 2,
            "dbh_m": dbh,
            "leaf_area_m2": 9,
            "stems": stems,
            "leaf_length_m": 0.05,
            "leaves": 900,
        }
        for h in (9, 10, 11)
    ]
    return {"seeds": seeds, "florets": 0, "leaflets": 1, "display_phase": 0.5}


class Measurements(unittest.TestCase):
    aspen = {
        "what": "trunk_diameter_m",
        "low": 0.25,
        "high": 0.25,
        "quote": "with a trunk 25 centimeters (10 in) in diameter",
        "context": "mature",
    }

    def test_equal_endpoints_show_one_size(self):
        self.assertEqual(bundle.size(self.aspen, ["low", "high"]), "25 cm")

    def test_typical_mature_diameter(self):
        self.assertEqual(bundle.fact(self.aspen), "- trunk thickness: 25 cm (mature)")

    def test_supported_endpoints_and_bounds(self):
        for low, high, quote, expected in (
            (8, 8, "wider than 8 metres", "8 m or more"),
            (15, 15, "can grow up to 15m in height", "up to 15 m"),
            (None, 12, "12 m", "up to 12 m"),
            (8, None, "8 m", "8 m or more"),
            (8, 12, "8 to 12 m", "8 to 12 m"),
            (8, 12, "12 m", "up to 12 m"),
            (8, 12, "8 m", "8 m or more"),
        ):
            with self.subTest(quote=quote, low=low, high=high):
                f = dict(what="height_m", low=low, high=high, quote=quote, context="mature")
                self.assertEqual(bundle.fact(f), f"- height: {expected} (mature)")

    def test_only_the_qualified_measurement_gets_a_bound(self):
        for quote, expected in (
            ("up to 15 m tall with a trunk 25 cm thick", "25 cm"),
            ("can surpass 30 inches DBH and 25 cm in spread", "25 cm"),
            ("more than three feet in diameter", "90 cm or more"),
            ("can surpass 25 cm in diameter", "25 cm or more"),
            ("diameter >25 cm", "25 cm or more"),
        ):
            value = 0.9 if "three" in quote else 0.25
            f = self.aspen | dict(low=value, high=value, quote=quote)
            with self.subTest(quote=quote):
                self.assertEqual(bundle.fact(f), f"- trunk thickness: {expected} (mature)")

    def test_leaf_limits_apply_only_to_the_attached_measure(self):
        for value, quote, expected in (
            (0.35, "are up to 35 x 5cm", "up to 35 cm"),
            (0.35, "are up to 35 × 5cm", "up to 35 cm"),
            (0.02, "less than 2 cm long", "less than 2 cm"),
            (0.05, "Leaf blade length: < 2 inches", "less than 5 cm"),
            (0.02, "no less than 2 cm long", "2 cm or more"),
            (0.02, "not less than 2 cm long", "2 cm or more"),
            (0.02, "not more than 2 cm long", "up to 2 cm"),
            (0.02, "up to 35 × 5cm with leaves 2 cm long", "2 cm"),
            (0.02, "less than 1 m tall, leaves 2 cm long", "2 cm"),
        ):
            with self.subTest(quote=quote):
                f = dict(what="leaf_length_m", low=value, high=value, quote=quote, context="one blade")
                self.assertEqual(bundle.fact(f), f"- leaf blade length: {expected} (one blade)")

    def test_no_line_without_a_supporting_quote(self):
        self.assertIsNone(bundle.fact(self.aspen | {"quote_found": False}))
        self.assertIsNone(bundle.fact(self.aspen | {"quote": "15 m tall"}))


class Numbers(unittest.TestCase):
    def test_a_trunk_too_thick_is_a_fault_whatever_the_stems(self):
        for stems in ({}, {"stems": 3}):
            thick = [f[:2] for f in rules.judge(PACK, numbers(dbh=0.9, **stems), 50, 0.5)]
            self.assertEqual(thick, [("S", "major")])


class Run(unittest.TestCase):
    """One run folder from the pictures to the result, the judges' answers written by hand."""

    def setUp(self):
        self.folder = tempfile.TemporaryDirectory()
        self.addCleanup(self.folder.cleanup)
        self.run_dir = self.folder.name
        family = {"age": 50, "bloom": {"displayPhase": 0.5}}
        trees = [
            {"item": i, "scientific": f"Arbor {i}", "common": i, "families": [family], "seeds": [1, 2, 3]}
            for i in ("good", "bad", "torn", "blank", "bare")
        ]
        write(self.run_dir + "/trees.json", trees)
        for tree in trees[:-1]:
            at = f"{self.run_dir}/drawn/{tree['item']}"
            write(
                f"{self.run_dir}/packs/{tree['item']}/checked.json", PACK | {"scientific": tree["scientific"]}
            )
            write(at + "/numbers.json", numbers())
            write(at + "/pairs.json", {})
            for picture in ("whole", "close", "card"):
                write(f"{at}/{picture}.jpg", "")
        self.enterContext(unittest.mock.patch.object(bundle, "stamp", lambda *a: None))
        self.enterContext(
            unittest.mock.patch.object(bundle, "pairs", lambda run, item, target: write(target, ""))
        )

    def answer(self, step, said):
        """`said` holds the findings by item; an item that is not in it was not opened."""
        with open(f"{self.run_dir}/{step}.json") as f:
            held = json.load(f)
        lines = [
            f"{name} | {' '.join(h['marks']) if h['item'] in said else 'none'} | {said.get(h['item'], 'none')}\n"
            for name, h in held.items()
        ]
        write(f"{self.run_dir}/answers/{step}.0.txt", "".join(lines))
        return {h["item"] for h in held.values()}

    def entries(self):
        with open(self.run_dir + "/faults.json") as f:
            return {e["item"]: e for e in json.load(f)}

    def test_from_pictures_to_result(self):
        check.main("judge", self.run_dir)
        with open(self.run_dir + "/first/0.md") as f:
            prompt = f.read()
        self.assertTrue(prompt.startswith("You examine"))
        self.assertNotIn("{", prompt.split("Your last message")[0])
        for word in ("/good", "/torn", "PASS", "REFUSE"):
            self.assertNotIn(word, prompt)
        self.answer("first", {"good": "C:minor:pale", "bad": "T:major:a pole", "torn": "none"})
        second = {"good": "none", "bad": "T:fatal:a post ; K:major:one leader", "blank": "none"}
        self.assertEqual(self.answer("second", second), {"good", "bad", "torn", "blank"})
        check.main("faults", self.run_dir)
        entries = self.entries()
        self.assertEqual({i for i, e in entries.items() if e["judged"]}, {"good", "bad"})
        self.assertEqual(entries["good"]["notes"], ["first judge: C:minor:pale"])
        self.assertEqual([f["text"] for f in entries["bad"]["faults"]], ["a pole", "a post", "one leader"])
        with self.assertRaises(SystemExit):  # it never writes over the sorter's work
            check.main("faults", self.run_dir)
        check.main("result", self.run_dir)
        with open(self.run_dir + "/RESULT.md") as f:
            text = f.read()
        for words in ("at reach: 1", "not finished: 1", "not judged: 3", "**open** T, major: a pole"):
            self.assertIn(words, text)

    def test_the_next_round_keeps_the_endings_of_the_last(self):
        old = {"id": 4, "round": 2, "by": "second judge", "letter": "B", "severity": "major", "text": "smooth"}
        old |= {"ending": "defect", "report": "issue 9"}
        before = {"item": "9", "scientific": "Arbor bad", "common": "bad", "judged": True, "notes": ["pale"]}
        write(self.run_dir + "/last/faults.json", [before | {"faults": [old]}])
        check.main("judge", self.run_dir)
        self.answer("first", {"bad": "T:major:a pole"})
        self.answer("second", {"bad": "none"})
        check.main("faults", self.run_dir, self.run_dir + "/last")
        self.assertEqual(self.entries()["bad"]["notes"], ["pale"])
        held, new = self.entries()["bad"]["faults"]
        self.assertEqual((held, new["id"], new["round"]), (old, 5, 3))

    def test_a_tree_that_cannot_be_measured_is_never_at_reach(self):
        unmeasured = numbers()
        unmeasured["seeds"] = [dict.fromkeys(seed) for seed in unmeasured["seeds"]]
        write(self.run_dir + "/drawn/good/numbers.json", unmeasured)
        write(self.run_dir + "/packs/torn/checked.json", PACK)  # of another species
        check.main("judge", self.run_dir)
        none = {"good": "none", "bad": "none", "blank": "none"}
        self.assertNotIn("torn", self.answer("first", none))
        self.answer("second", none)
        check.main("faults", self.run_dir)
        words = {i: faults.word(e, {}, self.run_dir) for i, e in self.entries().items()}
        self.assertEqual(
            (words["good"], words["bad"], words["torn"]), ("not finished", "at reach", "not judged")
        )

    def test_a_judge_who_did_not_open_the_pictures_is_not_read(self):
        write(self.run_dir + "/first.json", {"i1": {"item": "a", "marks": ["K4", "T9", "B2", "R7"]}})
        for marks, unread in (("K4 T9 B2 R7", False), ("K4 T9 B2 A2", False), ("K4 T9", True)):
            write(
                self.run_dir + "/answers/first.0.txt", f"i1 | {marks} | X:later:no strips ; Z9:odd\n"
            )
            got = read(self.run_dir, "first")["a"]
            self.assertEqual(got is None, unread)
        write(self.run_dir + "/answers/first.0.txt", "i1 | K4 T9 B2 R7 | X:later:no strips ; Z9:odd\n")
        self.assertEqual(
            read(self.run_dir, "first")["a"],
            [("X", "later", "no strips"), ("?", "unsure", "Z9:odd")],
        )


if __name__ == "__main__":
    unittest.main()
