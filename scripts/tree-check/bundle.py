"""Lays out what a judge may see, and nothing else.

Writes <run>/<step>/<batch>/<name>/ with whole, close, pairs and card pictures
and sheet.txt, and <run>/<step>/<batch>.md, the prompt. The names and the marks
stand in <run>/<step>.json, outside the folders a judge is given.
"""

import datetime
import json
import os
import random
import re
import subprocess as sp

import rules
from refs import MEASURE, least, normalize_measurements, supported

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
LETTERS = "ACDEFHJKLMNPRTUVWXY"
SHOWN = ("whole", "close", "pairs", "card")


def date(tree):
    """The age and the time of year a tree is sold under."""
    family = tree["families"][0]
    return family["age"], family["bloom"]["displayPhase"]


def stamp(source, target, mark):
    """The picture with its mark in the corner, which shows that a judge opened it."""
    label = [
        "-background",
        "#ffd400",
        "-fill",
        "black",
        "-font",
        "Liberation-Sans-Bold",
        "-pointsize",
        "30",
        f"label: {mark} ",
    ]
    place = ["-gravity", "NorthWest", "-geometry", "+0+0", "-composite", "-quality", "88"]
    sp.run(["magick", source, "(", *label, ")", *place, target], check=True)


def pair_tile(path, crop, text):
    """One side of a pair: the picture in 700 x 700 over its caption."""
    cut = ["-crop", crop, "+repage"] if crop else []
    fit = ["-resize", "700x700", "-background", "gray20", "-gravity", "center", "-extent", "700x700"]
    caption = [
        "(",
        "-size",
        "700x64",
        "-background",
        "gray90",
        "-fill",
        "black",
        "-font",
        "Liberation-Sans",
        "-pointsize",
        "22",
        f"caption:{text}",
        ")",
        "-append",
    ]
    return ["(", path, *cut, *fit, *caption, "-bordercolor", "gray20", "-border", "3", "+gravity", ")"]


def pairs(run, item, target):
    """Ours left, the real plant right, one row a part, from drawn/<item>/pairs.json:
    {part: {ours, ours_stage, real, stage, known_by, crop?}}. Paths start at the run
    folder. stage is the real plant's age or size, known_by how that is known; crop
    (WxH+X+Y) is of the photograph."""
    with open(f"{run}/drawn/{item}/pairs.json") as f:
        given = json.load(f)
    tiles = []
    for part in ("whole", "leaves", "trunk"):
        row = given.get(part, {})
        lacks = [k for k in ("ours", "ours_stage", "real", "stage", "known_by") if not row.get(k)]
        if lacks:
            raise SystemExit(f"{item}/pairs.json: {part} lacks {', '.join(lacks)}")
        real = f"Real, {part}: {row['stage']}. Known by: {row['known_by']}"
        tiles += [
            "(",
            *pair_tile(f"{run}/{row['ours']}", None, f"Ours, {part}: {row['ours_stage']}"),
            *pair_tile(f"{run}/{row['real']}", row.get("crop"), real),
            "+append",
            ")",
        ]
    sp.run(["magick", *tiles, "-append", "-quality", "88", target], check=True)


BOUND = re.compile(
    r"(\bup to|[<>]|\bcan surpass|\b(?:(?:no|not) )?(?:more|less) than)\s*"
)


def single_size(f, length):
    quote = normalize_measurements(f.get("quote", ""))
    for cue in BOUND.finditer(quote):
        measure = MEASURE.match(quote, cue.end())
        if not measure or not supported(f["low"], measure.group()):
            continue
        if cue[1] in ("up to", "no more than", "not more than"):
            return f"up to {length}"
        if cue[1] in ("less than", "<"):
            return f"less than {length}"
        return f"{length} or more"
    return f"{length} or more" if quote and least(f) else length


def size(f, ends):
    unit, k = ("m", 1) if (f.get("high") or f.get("low")) >= 1 else ("cm", 100)
    low, high = (f"{f[e] * k:.3g}" if e in ends else None for e in ("low", "high"))
    if low and high:
        if f["low"] != f["high"]:
            return f"{low} to {high} {unit}"
        return single_size(f, f"{low} {unit}")
    return f"up to {high} {unit}" if high else f"{low} {unit} or more"


NAMES = {
    "height_m": "height",
    "spread_m": "spread",
    "trunk_diameter_m": "trunk thickness",
    "leaf_length_m": "leaf blade length",
    "leaflet_length_m": "leaflet length",
    "leaf_total_length_m": "length of the whole compound leaf",
    "leaf_form": "leaf",
    "flower_time": "flowers",
    "flower_look": "flower",
    "fruit_look": "fruit",
    "evergreen": "evergreen or not",
    "habit": "habit",
    "bark": "bark",
    "height_at_age_m": "height at an age",
}


def fact(f):
    """One source's fact as a line, or none where its own quote does not support it."""
    name = NAMES.get(f["what"], f["what"])
    if f.get("quote_found") is False:
        return None
    if "value" in f and f.get("low") is None:
        months = ", ".join(map(str, f.get("months") or []))
        when = f" (months {months}, {f.get('hemisphere', 'north')})" if months else ""
        return f"- {name}: {f['value']}{when}"
    if not f.get("low") and least(f):
        f = f | {"low": f["high"], "high": None}
    ends = [k for k in ("low", "high") if f.get(k) and supported(f[k], f["quote"])]
    return f"- {name}: {size(f, ends)} ({f.get('context', '')})" if ends else None


def sheet(pack, tree, name, numbers):
    """What a judge reads: name, age, date, the sources' facts, our measurements."""
    age, phase = date(tree)
    day = datetime.date(2026, 12, 21) + datetime.timedelta(days=round(phase * 365.25))
    out = [
        f"Item {name}",
        f"Sold as: {pack['scientific']} ({pack['common']}), {age:g} years old",
        f"Date shown: about {day.day} {day:%B}, northern hemisphere",
        "",
        "Published sources say:",
    ]
    out += filter(None, map(fact, pack["facts"]))
    out += ["", "How to recognise it:", *(f"- {d}" for d in pack["diagnostic"])]
    if pack.get("conflicts"):
        out += ["", f"Where sources disagree: {pack['conflicts']}"]
    out += ["", "Measured on the drawn trees, specimens 1, 2, 3:"]
    for label, key, k, unit in (
        ("height", "height_m", 1, "m"),
        ("spread", "crown_width_m", 1, "m"),
        ("trunk thickness at 1.3 m, of the thickest stem", "dbh_m", 100, "cm"),
        ("typical blade or leaflet length", "leaf_length_m", 100, "cm"),
    ):
        got = [f"{s[key] * k:.3g}" if s.get(key) else "not measured" for s in numbers["seeds"]]
        out.append(f"- {label}: {', '.join(got)} {unit}")
    return "\n".join(out) + "\n"


def batches(trees, size, rng):
    """Even batches in random order, no species twice in one."""
    n = max(1, round(len(trees) / size))
    for _ in range(9999):
        rng.shuffle(trees)
        got = [trees[k::n] for k in range(n)]
        if all(len({t["scientific"] for t in b}) == len(b) for b in got):
            return got
    raise SystemExit("no order keeps a species out of a batch twice")


def prompt(folder, names):
    """rubric.md without its notes to us, filled in for one batch."""
    with open(HERE + "/rubric.md") as f:
        text = re.sub(r"<!--.*?-->\n", "", f.read(), flags=re.S)
    place = os.path.relpath(folder, REPO)
    return (
        text.replace("{n}", str(len(names))).replace("{folder}", place).replace("{items}", ", ".join(names))
    )


def lay_out(run, step, trees, size=10):
    """Every tree under a neutral name, in batches of about `size`."""
    os.makedirs(run + "/answers", exist_ok=True)
    rng = random.Random(f"{os.path.abspath(run)} {step}")
    names = [a + b + c + d for a in "bdfgklmnprst" for b in "aeiou" for c in "bdgklmnprstvz" for d in "aeiou"]
    rng.shuffle(names)
    held = {}
    for n, group in enumerate(batches(list(trees), size, rng) if trees else []):
        order = [names.pop() for _ in group]
        for name, tree in zip(order, group):
            folder, item = f"{run}/{step}/{n}/{name}", tree["item"]
            os.makedirs(folder)
            marks = [rng.choice(LETTERS) + rng.choice("23456789") for _ in SHOWN]
            pairs(run, item, folder + "/unmarked.jpg")
            for picture, mark in zip(SHOWN, marks):
                source = (
                    f"{run}/drawn/{item}/{picture}.jpg" if picture != "pairs" else folder + "/unmarked.jpg"
                )
                stamp(source, f"{folder}/{picture}.jpg", mark)
            os.remove(folder + "/unmarked.jpg")
            with open(f"{run}/packs/{item}/checked.json") as f, open(f"{run}/drawn/{item}/numbers.json") as g:
                text = sheet(json.load(f), tree, name, json.load(g))
            with open(folder + "/sheet.txt", "w") as f:
                f.write(text)
            held[name] = {"item": item, "marks": marks}
        with open(f"{run}/{step}/{n}.md", "w") as f:
            f.write(prompt(f"{run}/{step}/{n}", order))
        print(f"prompt {run}/{step}/{n}.md, answer to {run}/answers/{step}.{n}.txt")
    with open(f"{run}/{step}.json", "w") as f:
        json.dump(held, f, indent=1)
