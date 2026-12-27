"""The answer on an engine gap and its filing, without a tree."""

import copy
import os
import subprocess as sp
import sys
import tempfile
import unittest
import unittest.mock

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gap
import tries
from test_tree_check import write

ROWS = """### `/canopy/lift`

Turns a leaf up.

- real, -, [-1, 1], default 0
- read by expand; removed growth path: as the direct build
- dormant: a crown of fronds

### `/material/gloss`

- real, share, [0, 1], default 0
- read by draw; removed growth path: as the direct build

### `/canopy/order`

- count (u32), -, [0, ∞], default 0
- read by grow; removed growth path: as the direct build

### `/canopy/whorl`

- count (u32), -, [1, 3], default 1
- read by grow; removed growth path: as the direct build
"""
GAP = {
    "title": "A leaf turns over in the wind",
    "tree": "Test tree (900), 50 years, seeds 1 to 3",
    "fault": "L:major:leaves never turn",
    "session": "s",
    "from": 0,
    "picture": 1,
    "missing": "A petiole that twists.",
    "cause": "a cause",
    "organ": "none",
    "seeds": "differ",
    "acceptance": "A test is red today.",
    "rows": [{"row": "/canopy/lift", "why": "tips, never twists", "tries": [1, 2, 3, 4]}],
    "proposal": {
        "row": "/canopy/petioleTwist",
        "meaning": "How far a stalk twists.",
        "unit": "rad",
        "low": 0,
        "high": 3,
    },
    "known": {"wind-bends-twigs": "bends wood, not stalks"},
}


class Gap(unittest.TestCase):
    """The answer hangs on the tries and on the specs, both written by hand in a root of the test's own."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = folder.name
        write(self.root + "/docs/parameters.md", ROWS)
        write(
            self.root + "/.flow/specs/open/wind-bends-twigs.md",
            "# Twigs turn in the wind\n\n## Decision Context\n\n- before\n",
        )
        self.iteration(0, None, "a")
        for n, (value, shape) in enumerate(((-1, "b"), (-0.5, "c"), (0.5, "d"), (1, "e")), 1):
            self.iteration(n, value, shape)
        self.gap = copy.deepcopy(GAP)

    def iteration(self, n, value, shape, row="/canopy/lift", generator="one"):
        at = f"{self.root}/.tune/s/iter/{n}"
        write(at + "/patch.json", {"parent": 0, "set": {row: value}} if n else {})
        write(
            at + "/metrics.json",
            {"generator": generator}
            | (
                {"status": "ok", "mean": {"height_m": 9}, "seeds": {"1": {"geometry": shape}}}
                if shape
                else {"status": "refused", "refusal": "too much"}
            ),
        )
        write(at + "/sheet.png", "")

    def said(self):
        return gap.answer(self.gap, self.root)

    def test_a_full_proof_is_an_engine_change(self):
        self.assertEqual(self.said(), ("engine change", [], None))
        self.iteration(4, 1, None)  # an end the generator refuses counts as tried
        self.assertEqual(self.said()[0], "engine change")

    def test_a_row_that_should_act_and_does_not_is_a_defect(self):
        for n, value in enumerate((-1, -0.5, 0.5, 1), 1):
            self.iteration(n, value, "a")
        answer, notes, _ = self.said()
        self.assertEqual(answer, "not known")
        self.assertIn("may be asleep", notes[0])
        self.gap["rows"][0]["awake"] = "it bears no fronds"
        self.assertEqual(self.said()[0], "defect")
        with self.assertRaises(SystemExit):
            gap.file(self.gap, self.root)

    def test_a_row_that_only_switches_is_noticed(self):
        self.iteration(3, 0.5, "c")
        self.assertIn("same tree", self.said()[1][0])

    def test_a_row_of_shading_needs_words_on_what_was_seen(self):
        for n, value in enumerate((0, 0.25, 0.75, 1), 1):
            self.iteration(n, value, "a", "/material/gloss")
        self.gap["rows"][0]["row"] = "/material/gloss"
        self.assertIn("`seen`", self.said()[1][0])
        self.gap["rows"][0]["seen"] = "the leaves shine, and hang as before"
        self.assertEqual(self.said()[0], "engine change")

    def test_a_count_is_tried_in_whole_numbers(self):
        rows = gap.catalogue(self.root)
        self.assertEqual([repr(v) for v in tries.points(rows["/canopy/whorl"])], ["1", "2", "3"])
        self.assertEqual(tries.points(rows["/canopy/order"]), [])
        for n, (value, shape) in enumerate(((1, "a"), (2, "b"), (3, "c")), 1):
            self.iteration(n, value, shape, "/canopy/whorl")
        self.gap["rows"][0] |= {"row": "/canopy/whorl", "tries": [1, 2, 3]}
        self.assertEqual(self.said()[0], "engine change")
        self.gap["rows"][0]["row"] = "/canopy/order"
        self.assertIn("no upper bound", self.said()[1][0])

    def test_a_session_without_the_shape_is_measured_again(self):
        for n, value in enumerate((None, -1, -0.5, 0.5, 1)):
            self.iteration(n, value, "a")
            at = f"{self.root}/.tune/s/iter/{n}/metrics.json"
            write(at, tries.load(at) | {"seeds": {"1": {}}})
        self.gap["rows"][0]["awake"] = "it bears no fronds"
        self.assertEqual(self.said()[0], "not known")
        self.assertIn("tune eval", self.said()[1][0])

    def test_two_generators_are_not_compared(self):
        self.iteration(2, -0.5, "c", generator="two")
        self.assertIn("two generators", self.said()[1][0])

    def test_missing_proof_is_named(self):
        def without(change, words):
            self.gap = copy.deepcopy(GAP)
            change(self.gap)
            answer, notes, _ = self.said()
            self.assertEqual(answer, "not known", words)
            self.assertIn(words, "\n".join(notes))

        without(lambda g: g["rows"][0].update(tries=[2, 3]), "no try at -1")
        without(lambda g: g["rows"][0].update(tries=[1, 2, 4]), "fewer than two tries between")
        without(lambda g: g["rows"][0].pop("why"), "`why`")
        without(lambda g: g["rows"].append({"row": "/canopy/none", "why": "x"}), "no such row")
        without(lambda g: g.update(rows=[]), "rows")
        without(lambda g: g.update(cause=""), "cause")
        without(lambda g: g.update(picture=9), "picture")
        without(lambda g: g.update(fault="L:minor:a bit stiff"), "only a fatal or major")
        without(lambda g: g["proposal"].update(low=1), "holds 0")
        without(lambda g: g["proposal"].update(row="/canopy/lift"), "exists; give a range")
        without(lambda g: g["proposal"].update(meaning="As the test tree does."), "names the species")
        without(lambda g: g.update(known={}), "wind-bends-twigs")

    def test_a_row_that_stops_too_early_is_asked_to_reach_further(self):
        self.gap["proposal"] |= {"row": "/canopy/lift", "low": -1, "high": 2}
        # The finished spec that built the row says nothing on how far it should reach.
        write(self.root + "/.flow/specs/leaf-turns.md", "# A leaf turns over\n\n## Acceptance\n\n`/canopy/lift` acts.\n")
        self.assertEqual(self.said(), ("engine change", [], None))
        sp.run(["git", "init", "-q", "-b", "work", self.root], check=True)
        with unittest.mock.patch.object(gap, "picture", lambda source, target: write(target, "")):
            path = gap.file(self.gap, self.root)
        with open(f"{self.root}/{path}") as f:
            text = f.read()
        self.assertIn("**What stops it?** A setting stops too early (`/canopy/lift`, needed -1 to 2).", text)
        self.assertIn("`/canopy/lift` (rad, -1 to 2) reaches this far", text)
        # Another tree joins a spec from before the reasons were named.
        self.gap["known"] = {"wind-bends-twigs": "same", path.split("/")[-1][:-3]: "another gap"}
        with unittest.mock.patch.object(gap, "picture", lambda source, target: write(target, "")):
            path = gap.file(self.gap, self.root)
        with open(f"{self.root}/{path}") as f:
            self.assertIn("A setting stops too early (`/canopy/lift`, needed -1 to 2). L:major", f.read())
        without = self.gap.pop("rows")
        self.assertEqual(self.said()[0], "not known")
        self.gap["rows"] = without
        for n, (value, shape) in enumerate(((1, "a"), (2, "b"), (3, "c")), 1):
            self.iteration(n, value, shape, "/canopy/whorl")
        self.gap["rows"][0] |= {"row": "/canopy/whorl", "tries": [1, 2, 3]}
        self.assertIn("has to be tried too", self.said()[1][0])

    def test_the_reasons_are_those_of_the_form(self):
        with open(f"{tries.REPO}/.github/ISSUE_TEMPLATE/1-tree.yml") as f:
            form = f.read()
        for reason in (gap.NO_SETTING, gap.TOO_EARLY):
            self.assertIn(f"        - {reason}\n", form)

    def test_two_needs_that_pull_against_each_other_are_one_gap(self):
        for same in (1, "1"):
            self.gap["against"] = {"fault": "K:major:one leader", "picture": same}
            self.assertIn("another iteration", self.said()[1][0])
        self.gap["against"] = {"fault": "one leader", "picture": 4}
        self.assertIn("the other fault", self.said()[1][0])
        self.gap["against"]["fault"] = "K:major:one leader"
        self.assertEqual(self.said()[0], "engine change")
        sp.run(["git", "init", "-q", "-b", "work", self.root], check=True)
        with unittest.mock.patch.object(gap, "picture", lambda source, target: write(target, "")):
            path = gap.file(self.gap, self.root)
        with open(f"{self.root}/{path}") as f:
            text = f.read()
        for words in ("leaves never turn", "K:major:one leader", "try-s-1.jpg", "try-s-4.jpg"):
            self.assertIn(words, text)
        kept = os.listdir(f"{self.root}/.flow/evidence/a-leaf-turns-over-in-the-wind")
        self.assertEqual(sorted(kept), ["gap-s.json", "try-s-1.jpg", "try-s-4.jpg"])

    def test_one_spec_a_gap(self):
        def branch(name):
            sp.run(["git", "init", "-q", "-b", name, self.root], check=True)

        def spec_text(path):
            with open(f"{self.root}/{path}") as f:
                return f.read()

        self.enterContext(
            unittest.mock.patch.object(gap, "picture", lambda source, target: write(target, ""))
        )
        branch("master")
        with self.assertRaises(SystemExit):
            gap.file(self.gap, self.root)
        sp.run(["git", "-C", self.root, "symbolic-ref", "HEAD", "refs/heads/work"], check=True)
        path = gap.file(self.gap, self.root)
        self.assertEqual(path, ".flow/specs/open/a-leaf-turns-over-in-the-wind.md")
        self.assertIn("**What stops it?** No setting for it.", spec_text(path))
        self.assertIn("| `/canopy/lift` | -1, -0.5, 0.5, 1 | the shape, no metric |", spec_text(path))
        # A second gap under the same title never writes over the first.
        first = spec_text(path)
        self.gap["proposal"]["row"] = "/canopy/stalkTwist"
        self.gap["known"]["a-leaf-turns-over-in-the-wind"] = "another gap"
        with self.assertRaisesRegex(SystemExit, "choose another"):
            gap.file(self.gap, self.root)
        self.assertEqual(spec_text(path), first)
        # A longer row that begins the same is another row.
        self.gap |= {"title": "Leaves twist", "proposal": self.gap["proposal"] | {"row": "/canopy/petiole"}}
        self.assertEqual(self.said(), ("engine change", [], None))
        # A spec that names the proposed row has to be answered, and `same` joins it, once.
        self.gap = copy.deepcopy(GAP)
        self.assertIn(path, self.said()[1][0])
        self.gap["known"]["a-leaf-turns-over-in-the-wind"] = "same"
        os.rename(self.root + "/.tune/s", self.root + "/.tune/t")
        self.gap |= {"session": "t", "tree": "Other tree (901)", "title": "Leaves twist"}
        for _ in range(2):
            self.assertEqual(gap.file(self.gap, self.root), path)
        self.assertEqual(spec_text(path).count("Other tree (901)"), 1)
        for picture in ("try-s-1.jpg", "try-t-1.jpg"):
            self.assertIn(picture, spec_text(path))
            self.assertTrue(
                os.path.exists(f"{self.root}/.flow/evidence/a-leaf-turns-over-in-the-wind/{picture}")
            )
        # A gap that a spec has under another name.
        self.gap["proposal"]["row"], self.gap["known"] = (
            "/canopy/other",
            {
                "wind-bends-twigs": "same",
                "a-leaf-turns-over-in-the-wind": "another gap",
            },
        )
        self.assertEqual(gap.file(self.gap, self.root), ".flow/specs/open/wind-bends-twigs.md")
        self.assertIn(
            "Context\n\n- before",
            spec_text(".flow/specs/open/wind-bends-twigs.md").replace(
                [
                    x
                    for x in spec_text(".flow/specs/open/wind-bends-twigs.md").splitlines(True)
                    if "Other" in x
                ][0],
                "",
            ),
        )

    def test_the_real_catalogue_is_read(self):
        rows = gap.catalogue()
        self.assertGreater(len(rows), 400)
        self.assertGreater(sum(bool(r) for r in rows.values()), 440)
        self.assertTrue(rows["/canopy/clumpSystemOrder"]["count"])
        self.assertEqual(rows["/surface/flareRadius"]["bounds"], (1, 8))


if __name__ == "__main__":
    unittest.main()
