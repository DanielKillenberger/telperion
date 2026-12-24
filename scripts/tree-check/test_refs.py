"""The size or age of a photographed plant: what is believed and what is refused, without the network."""

import contextlib
import io
import json
import os
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import refs

CAPTION = "Oak in the park, planted in 1932. It is 14 m tall and 3.14 m around, some say 1,200 years old."


def photo(taken="2019-05-04 10:12:00", text=CAPTION):
    return {"title": "a", "page": "https://c.org/a", "author": "", "licence": "", "text": text, "taken": taken, "rows": 1024}


def stage(taken="2019-05-04", **said):
    return refs.sized("", photo(taken), said)[0]


class Sizes(unittest.TestCase):
    def test_what_the_caption_supports(self):
        for what, value, quote, is_ in (
            ("height_m", 14, "It is 14 m tall", "14 m tall"),
            ("trunk_girth_m", 3.14, "3.14 m around", "trunk 1 m thick"),
            ("age_years", 1200, "1,200 years old", "1200 years old"),
            ("planted", 1932, "planted in 1932", "87 years old"),
        ):
            self.assertEqual(stage(what=what, value=value, quote=quote), is_)

    def test_what_it_does_not_support_is_refused(self):
        for said in (
            {"what": "height_m", "value": 20, "quote": "It is 14 m tall"},
            {"what": "height_m", "value": 20, "quote": "It is 20 m tall"},
            {"what": "age_years", "value": 120, "quote": "1,200 years old"},
            {"what": "planted", "value": 1932, "quote": "planted in 1932", "taken": "unknown"},
            {"what": "planted", "value": 1932, "quote": "planted in 1932", "taken": "1910"},
            {"what": "planted", "value": 1932, "quote": "planted in 1932", "taken": "2000–19"},
            {"what": "planted", "value": 14, "quote": "It is 14 m tall"},
            {"what": "age_years", "value": 14, "quote": "It is 14 m tall"},
            {"what": "spread_m", "value": 14, "quote": "It is 14 m tall"},
        ):
            with self.assertRaises(ValueError, msg=said):
                stage(**said)

    def test_a_number_is_never_cut_short(self):
        for text, value, quote in (
            ("Oak, 114 m tall in 2020", 14, "14 m tall in 2020"),
            ("Oak, 3.5 m tall in 2020", 5, "5 m tall in 2020"),
            ("Oak, 1/2 m tall in 2020", 2, "2 m tall in 2020"),
            ("Eiche, 14,5 m tall", 5, "Eiche, 14,5 m tall"),
        ):
            with self.assertRaises(ValueError, msg=text):
                refs.sized("", photo(text=text), {"what": "height_m", "value": value, "quote": quote})
        for text, value, quote in (
            ("Eiche, 14,5 m tall", 14.5, "Eiche, 14,5 m tall"),
            ("Sämling, 0,125 m tall", 0.125, "Sämling, 0,125 m tall"),
            ("Seen in 2019. 14 m tall in 2020", 14, "14 m tall in 2020"),
            ("Seen in 2019 14 m tall in 2020", 14, "14 m tall in 2020"),
        ):
            got = refs.sized("", photo(text=text), {"what": "height_m", "value": value, "quote": quote})
            self.assertEqual(got[0], f"{value:g} m tall")

    def test_an_age_is_said_in_years(self):
        for value, quote in ((350, "350-400 years old"), (400, "350 to 400 years"), (80, "80 Jahre alt")):
            self.assertTrue(refs.aged(value, quote), quote)
        for value, quote in ((3, "3.5 years old"), (5, "3.5 years old"), (14, "aged 14 months")):
            self.assertFalse(refs.aged(value, quote), quote)
        for value, quote in ((1932, "planted in 1932, measured in 2010"), (1932, "1932 gepflanzt"), (1932, "Planted on 4 May 1932")):
            self.assertTrue(refs.planted(value, quote), quote)
        for value, quote in (
            (2010, "planted in 1932, measured in 2010"),
            (2010, "Planting year unknown - measured in 2010"),
            (1990, "Planted in the late 1990s"),
            (1990, "Planted in 1990s"),
            (1930, "Planted in 1930-1932"),
            (14, "This plant is 14 m tall"),
        ):
            self.assertFalse(refs.planted(value, quote), quote)

    def test_a_day_is_one_day(self):
        for taken in ("2019", "2019-05-04", "2019-05-04 10:12:00", "4 May 2019", "Taken on\xa04 May 2019, 10:12"):
            self.assertEqual(refs.year(taken), 2019, taken)
        for taken in ("", "2000–19", "2019?", "circa 2019", "between 2000 and 2019", "2010s"):
            self.assertIsNone(refs.year(taken), taken)

    def test_a_lower_bound_with_a_decimal_comma(self):
        self.assertTrue(refs.least({"high": 14.5, "quote": "Height over 14,5 m"}))

    def test_a_person_at_the_foot(self):
        self.assertEqual(stage(what="person", tree=[100, 900], person=[815, 900]), "about 16 m tall")
        for tree, person in (
            ([0, 900], [815, 900]),  # the top is cut off
            ([100, 900], [890, 900]),  # too small to measure
            ([100, 900], [880, 980]),  # nearer than the plant
            ([100, 2000], [1900, 2000]),  # below the picture's last row
        ):
            with self.assertRaises(ValueError):
                stage(what="person", tree=tree, person=person)


class Candidates(unittest.TestCase):
    def test_a_size_comes_first_and_no_series_fills_the_list(self):
        def by(author, text):
            return photo(text=text) | {"author": author}

        series = [by("survey", f"Plot {n}, a man standing") for n in range(9)]
        found = [by("a", "A tree"), *series, by("b", "Champion, 50.6 m tall"), by("c", "Naturdenkmal PL-124")]
        got = [p["author"] for p in refs.likely(found)]
        self.assertEqual(got, ["b", "c", *["survey"] * 4, "a"])


class Pack(unittest.TestCase):
    def test_every_photograph_ends_with_a_stage(self):
        with tempfile.TemporaryDirectory() as d:
            with open(d + "/photos.json", "w") as f:
                json.dump({slot: photo() for slot in ("whole1", "whole2", "trunk", "bark", "leaves")}, f)
            said = {
                "whole1": {"what": "height_m", "value": 14, "quote": "It is 14 m tall"},
                "whole2": {"what": "height_m", "value": 30, "quote": "It is 14 m tall"},
                "bark": None,
                "leaves": {"unknown": "nothing to measure by"},
            }
            with open(d + "/pack.json", "w") as f:
                json.dump({"facts": [], "photographs": said}, f)
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                refs.check(d)
            with open(d + "/checked.json") as f:
                got = json.load(f)["photographs"]
        self.assertEqual(got["whole1"]["stage"], "14 m tall")
        self.assertEqual(got["whole1"]["known_by"], 'its caption: "It is 14 m tall"')
        for slot in ("whole2", "trunk", "bark", "leaves"):
            self.assertEqual(got[slot]["stage"], "size unknown")
            self.assertTrue(got[slot]["known_by"])
        self.assertIn("NO SIZE whole2", out.getvalue())
        self.assertIn("NO SIZE trunk", out.getvalue())
        self.assertNotIn("NO SIZE leaves", out.getvalue())
        self.assertIn("1 of 5 photographs", out.getvalue())


if __name__ == "__main__":
    unittest.main()
