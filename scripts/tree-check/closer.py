"""The guard against a repair that makes a tree worse. Two judges compare it before and
after with the photograph, three trees against three, and do not know which is which.
It goes back only when both find the older version closer. That nobody objects does not
show that the tree got better.

  python3 -I closer.py draw <run>   three trees of each version at the same seeds and cameras
  python3 -I closer.py lay  <run>   the pictures and one prompt a batch for each judge
  python3 -I closer.py read <run>   goes back, or stays

<run>/closer.json lists the pairs: [{"item", "scientific", "common", "before": family,
"after": family, "seeds": [three], "points": [the open faults, in words that name no version],
"photographs": {"whole", "leaves", "trunk": {"file", "caption"}}}]. Answers go to
<run>/answers/closer-<judge>.<batch>.txt. draw needs what draw.py needs.
"""

import glob
import json
import os
import random
import re
import subprocess as sp
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import draw
from bundle import HERE, LETTERS, REPO, stamp

VIEWS = ("whole", "leaves", "trunk")
JUDGES = ("first", "second")


def load(path):
    with open(path) as f:
        return json.load(f)


def cameras(tall, frame):
    """The camera of each view for a tree `tall` metres high. `frame` metres fill the
    whole picture of every tree of the pair, so sizes can be compared."""
    low = min(0.5, 0.6 / tall if tall > 6 else 0.12)
    return {
        "whole": {"fill": min(20, max(0.2, tall / frame)), "elevation": 3},
        "leaves": {"fill": max(3, min(20, tall / 1.6)), "targetHeight": 0.72, "elevation": 4},
        "trunk": {"distance": max(1.6, min(9, tall * 0.3)), "targetHeight": low, "elevation": 6},
    }


def draw_pair(folder, pair):
    """<folder>/<version>/<view><specimen>.png of both versions, all at one scale."""
    sizes = {}
    for version in ("before", "after"):
        raw = f"{folder}/{version}"
        os.makedirs(raw, exist_ok=True)
        for n in range(3):
            with open(f"{raw}/f{n}.json", "w") as f:
                json.dump(pair[version], f)
        # The unchanged pairs of the guard's test differ in nothing but `seeds_after`.
        seeds = pair.get("seeds_after", pair["seeds"]) if version == "after" else pair["seeds"]
        metrics = draw.measure(raw, seeds)
        if not all(draw.value(m, "height_m") for m in metrics):
            raise RuntimeError(f"{pair['item']}, {version}: the measuring tool refuses a tree")
        sizes[version] = [
            (seed, draw.value(m, "height_m"), draw.value(m, "crown_width_m") or 0)
            for seed, m in zip(seeds, metrics)
        ]
    frame = max(max(t * 1.12, w * 1.05 + 1.5, 2.4) for s in sizes.values() for _, t, w in s)
    draw.drawn(
        draw.still(
            f"{folder}/{version}", n, seed, f"{view}{n}", camera, [] if view == "whole" else ["--no-figure"]
        )
        for version, trees in sizes.items()
        for n, (seed, tall, _) in enumerate(trees)
        for view, camera in cameras(tall, frame).items()
    )


def tile(path, caption):
    fit = ["-resize", "760x700", "-background", "gray20", "-gravity", "center", "-extent", "760x700"]
    words = ["(", "-size", "760x60", "-background", "gray90", "-fill", "black", "-font", "Liberation-Sans"]
    # A short caption stays small, a long one shrinks until it fits.
    size = ["-pointsize", "20"] if len(caption) < 100 else []
    words += [*size, f"caption:{caption}", ")", "-append"]
    return ["(", path, *fit, *words, "-bordercolor", "gray20", "-border", "3", "+gravity", ")"]


def sheet(photograph, trees, letter, target):
    """The photograph and the three trees of one version, two by two."""
    tiles = [tile(photograph["file"], "PHOTOGRAPH. " + photograph["caption"])]
    tiles += [tile(path, f"{letter}, specimen {n}") for n, path in enumerate(trees, 1)]
    rows = [["(", *tiles[k], *tiles[k + 1], "+append", ")"] for k in (0, 2)]
    sp.run(["magick", *rows[0], *rows[1], "-append", "-quality", "88", target], check=True)


def lay(run, size=5):
    """Every pair under a neutral name. What one judge sees as A the other sees as B,
    so a liking for one side cannot make them agree."""
    pairs = load(run + "/closer.json")
    rng = random.Random(os.path.basename(os.path.abspath(run)) + "closer")
    rng.shuffle(pairs)
    names = rng.sample([a + b + c + d for a in "bdfghk" for b in "aeiou" for c in "lmnprst" for d in "aeiou"], len(pairs))
    os.makedirs(run + "/answers", exist_ok=True)
    key = {}
    for name, pair in zip(names, pairs):
        sides = ["before", "after"]
        rng.shuffle(sides)
        shown = [(x, view) for view in VIEWS if view in pair["photographs"] for x in "AB"]
        marks = [rng.choice(LETTERS) + rng.choice("23456789") for _ in shown]
        key[name] = {"item": pair["item"], "marks": marks, "first": dict(zip("AB", sides)), "second": dict(zip("BA", sides))}
        for judge in JUDGES:
            folder = f"{run}/closer/{judge}/{name}"
            os.makedirs(folder)
            for k, ((x, view), mark) in enumerate(zip(shown, marks), 1):
                drawn = f"{run}/closer/drawn/{pair['item']}/{key[name][judge][x]}"
                sheet(pair["photographs"][view], [f"{drawn}/{view}{n}.png" for n in range(3)], x, folder + "/raw.jpg")
                stamp(folder + "/raw.jpg", f"{folder}/{k}-{x}-{view}.jpg", mark)
                os.remove(folder + "/raw.jpg")
            with open(folder + "/sheet.txt", "w") as f:
                f.write(f"Species: {pair['common']} ({pair['scientific']}).\nPoints to compare:\n")
                f.writelines(f"{k}. {point}\n" for k, point in enumerate(pair["points"], 1))
    with open(HERE + "/closer.md") as f:
        prompt = f.read()
    for judge in JUDGES:
        for b in range(0, len(names), size):
            group = names[b : b + size]
            files = [os.path.relpath(p, REPO) for n in group for p in sorted(glob.glob(f"{run}/closer/{judge}/{n}/*"))]
            path = f"{run}/closer/{judge}.{b // size}.md"
            with open(path, "w") as f:
                told = prompt.replace("{n}", str(len(group))).replace("{items}", ", ".join(group))
                f.write(told.replace("{files}", "\n".join(files)))
            print(f"prompt {path}, answer to {run}/answers/closer-{judge}.{b // size}.txt")
    with open(run + "/closer/key.json", "w") as f:
        json.dump(key, f, indent=1)


def said(run, judge, key):
    """item -> "before", "after", "equal", or none where the judge missed more than one mark."""
    out = {}
    for path in sorted(glob.glob(f"{run}/answers/closer-{judge}.*.txt")):
        with open(path) as f:
            lines = f.readlines()
        for line in lines:
            cells = [c.strip().strip("`*") for c in line.strip().strip("|").split("|")]
            name, _, what = cells[0].partition(" ")
            if len(cells) < 3 or name not in key or what.strip() != "whole":
                continue
            seen = sum(x == y for x, y in zip(re.findall(r"[A-Z][2-9]", cells[1]), key[name]["marks"]))
            choice = key[name][judge].get(cells[2], cells[2].lower())
            read = seen >= len(key[name]["marks"]) - 1 and choice in ("before", "after", "equal")
            out[key[name]["item"]] = choice if read else None
    return out


def outcome(first, second):
    """The judges can only object, and only together."""
    if first is None or second is None:
        return "not compared"
    return "goes back" if first == second == "before" else "stays"


def read(run):
    key = load(run + "/closer/key.json")
    answers = [said(run, judge, key) for judge in JUDGES]
    out = {}
    for held in key.values():
        first, second = (a.get(held["item"]) for a in answers)
        out[held["item"]] = {"first": first, "second": second, "outcome": outcome(first, second)}
        print(held["item"], out[held["item"]])
    with open(run + "/closer/result.json", "w") as f:
        json.dump(out, f, indent=1)


def main(step, run):
    if step == "draw":
        for pair in load(run + "/closer.json"):
            folder = f"{run}/closer/drawn/{pair['item']}"
            if not os.path.exists(folder + "/after/trunk2.png"):
                draw_pair(folder, pair)
                print(pair["item"], "drawn", flush=True)
    elif step == "lay":
        lay(run)
    elif step == "read":
        read(run)
    else:
        raise SystemExit(__doc__)


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit(__doc__)
    main(*sys.argv[1:])
