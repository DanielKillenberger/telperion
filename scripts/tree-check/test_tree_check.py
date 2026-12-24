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
import rules
from verdict import coded, findings, outcome, read, together

judge = lambda text, verdict="PASS": {"findings": findings(text), "verdict": verdict}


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
            self.assertEqual(coded(found), "DOUBT")
        self.assertEqual(len(findings("T:minor:a ; Q:major:b ; B:minor:c")), 3)

    def test_a_semicolon_in_the_words_loses_nothing(self):
        self.assertEqual(
            findings("T:minor:straight ; should lean"), [("T", "minor", "straight; should lean")]
        )


class Later(unittest.TestCase):
    def test_later_is_kept_and_never_counts(self):
        found = findings("X:later:no strips")
        self.assertEqual(found, [("X", "later", "no strips")])
        self.assertEqual(coded(found), "PASS")

    def test_later_belongs_to_x_alone(self):
        self.assertEqual(coded(findings("B:later:smooth")), "DOUBT")
        self.assertEqual(coded(findings("X:major:no strips")), "DOUBT")


class TwoJudges(unittest.TestCase):
    def test_a_shared_fault_is_major_if_either_says_so(self):
        for c in "TKW":
            for a, b in (("major", "minor"), ("minor", "major"), ("unsure", "fatal")):
                one, two = together(findings(f"{c}:{a}:x"), findings(f"{c}:{b}:y"))
                self.assertEqual((coded(one), coded(two)), ("REFUSE", "REFUSE"), (c, a, b))

    def test_nothing_else_is_raised(self):
        for a, b in (("T:minor:x", "T:minor:y"), ("T:major:x", "K:minor:y"), ("B:major:x", "B:minor:y")):
            self.assertEqual(together(findings(a), findings(b)), (findings(a), findings(b)))

    def test_outcome(self):
        self.assertEqual(outcome(judge("none")), "PASS")
        self.assertEqual(outcome(judge("P:major:dark")), "CARD")
        self.assertEqual(outcome(judge("T:major:pole", "REFUSE")), "SECOND")
        self.assertEqual(outcome(judge("T:major:pole", "REFUSE"), judge("T:minor:a bit straight")), "REFUSE")
        self.assertEqual(outcome(judge("B:major:smooth", "REFUSE"), judge("B:minor:smooth")), "DOUBT")
        self.assertEqual(outcome(judge("B:major:smooth", "REFUSE"), judge("P:major:dark", "REFUSE")), "DOUBT")
        self.assertEqual(outcome(judge("none"), refused=True), "SECOND")
        self.assertEqual(outcome(judge("none"), judge("none"), refused=True), "DOUBT")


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


def numbers(dbh=0.25, stems=1, shoots=0):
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
    return {"seeds": seeds, "florets": 0, "leaflets": 1, "display_phase": 0.5, "basal_shoots": shoots}


class Numbers(unittest.TestCase):
    def test_a_trunk_among_several_stems_is_not_proven(self):
        thick = [f[:2] for f in rules.judge(PACK, numbers(dbh=0.9), 50, 0.5)]
        self.assertEqual(thick, [("S", "major")])
        for several in ({"stems": 3}, {"shoots": 0.4}):
            self.assertEqual(rules.judge(PACK, numbers(dbh=0.9, **several), 50, 0.5), [])
        tree = {"families": [{"age": 50, "bloom": {"displayPhase": 0.5}}]}
        self.assertIn("not proven", bundle.sheet(PACK, tree, "x", numbers(stems=3)))
        self.assertNotIn("not proven", bundle.sheet(PACK, tree, "x", numbers()))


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
        with open(f"{self.run_dir}/{step}.json") as f:
            held = json.load(f)
        lines = [
            f"{name} | {' '.join(h['marks']) if said[h['item']] else 'none'} | {said[h['item']] or 'PASS | none'}\n"
            for name, h in held.items()
        ]
        write(f"{self.run_dir}/answers/{step}.0.txt", "".join(lines))
        return {h["item"] for h in held.values()}

    def test_from_pictures_to_result(self):
        check.main("first", self.run_dir)
        with open(self.run_dir + "/first/0.md") as f:
            prompt = f.read()
        self.assertTrue(prompt.startswith("You examine"))
        self.assertNotIn("{", prompt.split("Your last message")[0])
        for word in ("good", "torn"):
            self.assertNotIn(f"/{word}", prompt)
        self.answer(
            "first",
            {
                "good": "PASS | none",
                "bad": "REFUSE | T:major:a pole",
                "blank": None,
                "torn": "REFUSE | B:major:smooth",
            },
        )
        check.main("second", self.run_dir)
        self.assertEqual(
            self.answer("second", {"bad": "PASS | T:minor:stiff", "torn": "PASS | none"}), {"bad", "torn"}
        )
        check.main("result", self.run_dir)
        with open(self.run_dir + "/result.json") as f:
            rows = {r["item"]: r for r in json.load(f)}
        self.assertEqual(
            {i: r["outcome"] for i, r in rows.items()},
            {
                "good": "publish",
                "bad": "fix",
                "torn": "ask the owner",
                "blank": "not judged",
                "bare": "not judged",
            },
        )
        self.assertEqual(rows["bad"]["to_sort"], [["first judge", "T", "major", "a pole"]])

    def test_a_tree_that_cannot_be_measured_goes_to_the_owner(self):
        unmeasured = numbers()
        unmeasured["seeds"] = [dict.fromkeys(seed) for seed in unmeasured["seeds"]]
        write(self.run_dir + "/drawn/good/numbers.json", unmeasured)
        write(self.run_dir + "/packs/torn/checked.json", PACK)
        check.main("first", self.run_dir)
        judged = self.answer("first", {"good": "PASS | none", "bad": "PASS | none", "blank": "PASS | none"})
        self.assertNotIn("torn", judged)  # its pack is of another species
        write(self.run_dir + "/packs/torn/checked.json", PACK | {"scientific": "Arbor torn"})
        check.main("second", self.run_dir)  # mended too late for this round, so it stays unjudged
        check.main("result", self.run_dir)
        with open(self.run_dir + "/result.json") as f:
            rows = {r["item"]: r["outcome"] for r in json.load(f)}
        self.assertEqual(
            (rows["good"], rows["bad"], rows["torn"]), ("ask the owner", "publish", "not judged")
        )

    def test_a_judge_who_did_not_open_the_pictures_is_not_read(self):
        write(self.run_dir + "/first.json", {"i1": {"item": "a", "marks": ["K4", "T9", "B2", "R7"]}})
        for marks, unread in (("K4 T9 B2 R7", False), ("K4 T9 B2 A2", False), ("K4 T9", True)):
            write(
                self.run_dir + "/answers/first.0.txt", f"i1 | {marks} | PASS | X:later:no strips ; Z9:odd\n"
            )
            got = read(self.run_dir, "first")["a"]
            self.assertEqual(got.get("unread", False), unread)
        write(self.run_dir + "/answers/first.0.txt", "i1 | K4 T9 B2 R7 | PASS | X:later:no strips ; Z9:odd\n")
        self.assertEqual(
            read(self.run_dir, "first")["a"]["findings"],
            [("X", "later", "no strips"), ("?", "unsure", "Z9:odd")],
        )


if __name__ == "__main__":
    unittest.main()
