"""python3 -m unittest score_test.py   in this folder."""
import json, os, sys, tempfile, unittest
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from score import coded, findings, outcome, read, together

judge = lambda text, verdict="PASS": {"findings": findings(text), "verdict": verdict}


class Findings(unittest.TestCase):
    def test_every_letter_of_the_draft_is_read(self):
        with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "briefs/owner-bar-draft.md")) as f:
            brief = f.read()
        listed = brief.split("Name each fault by letter:\n")[1].split("\n\n")[0]
        letters = [line[0] for line in listed.splitlines()]
        self.assertEqual(len(letters), 16)
        for c in letters:
            severity = "later" if c == "X" else "minor"
            self.assertEqual(findings(f"{c}:{severity}:words"), [(c, severity, "words")])

    def test_several_findings_and_none(self):
        self.assertEqual(findings("K:major:forks too high ; R:minor:leaves alike; W:unsure:where"),
                         [("K", "major", "forks too high"), ("R", "minor", "leaves alike"), ("W", "unsure", "where")])
        for text in ("none", "None.", "", "-", " none | "):
            self.assertEqual(findings(text), [], text)

    def test_what_cannot_be_read_asks_a_person(self):
        for text in ("Q:major:unknown letter", "T:severe:unknown severity", "T:too straight", "the trunk is a pole"):
            found = findings(text)
            self.assertEqual([f[:2] for f in found], [("?", "unsure")], text)
            self.assertIn(text, found[0][2])
            self.assertEqual(coded(found), "DOUBT")
        self.assertEqual(len(findings("T:minor:a ; Q:major:b ; B:minor:c")), 3)

    def test_a_semicolon_in_the_words_loses_nothing(self):
        self.assertEqual(findings("T:minor:straight ; should lean"), [("T", "minor", "straight; should lean")])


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
        self.assertEqual(outcome(judge("none"), refused=True), "SECOND")
        self.assertEqual(outcome(judge("none"), judge("none"), refused=True), "DOUBT")


class Read(unittest.TestCase):
    def test_the_line_of_an_answer_goes_through(self):
        with tempfile.TemporaryDirectory() as run:
            os.mkdir(run + "/answers")
            with open(run + "/pairs.json", "w") as f:
                json.dump({"i1": {"item": "a", "marks": ["K4", "T9", "B2", "R7"], "batch": 0}}, f)
            with open(run + "/answers/pairs.astra.0.txt", "w") as f:
                f.write("i1 | K4 T9 B2 R7 | PASS | X:later:no strips ; Z9:odd\n")
            got = read(run, "pairs", "astra")["a"]
        self.assertEqual(got["findings"], [("X", "later", "no strips"), ("?", "unsure", "Z9:odd")])
        self.assertEqual(got["coded"], "DOUBT")


if __name__ == "__main__":
    unittest.main()
