"""Lays out the pairs of COMPARISON-TEST.md for the two judges, from the pictures of the
owner's page: photograph, A and B, captions only, never the notes. Needs Pillow.

  lay_pairs.py <the page's folder> <folder for the pictures> <pairs.json>

`pairs.json` is the key: which drawing each judge sees as A. Nobody shows it to a judge."""

import json
import os
import random
import sys

from PIL import Image, ImageDraw, ImageFont

PAGE, OUT, KEY = sys.argv[1:]
FONT = ImageFont.load_default(20)
SCIENTIFIC = {
    "Ghost gum": "Corymbia aparrerinja", "Lime": "Tilia cordata", "Acacia": "Vachellia tortilis",
    "Teak": "Tectona grandis", "Rubber tree": "Hevea brasiliensis", "Crape myrtle": "Lagerstroemia indica",
    "Frangipani": "Plumeria rubra", "Witch hazel": "Hamamelis virginiana",
    "Windmill palm": "Trachycarpus fortunei", "Hawthorn": "Crataegus monogyna",
}
# Shown older against newer. COMPARISON-TEST.md says which of them count.
VERSIONS = ("Lime", "Acacia", "Rubber tree", "Crape myrtle", "Frangipani", "Ghost gum")
POINTS = ("trunk", "forking", "crown and limbs", "bark", "leaves and how they hang", "flowers and fruit")
WIDE, HIGH = 640, 860


def tile(path, caption):
    """One picture under its caption, and the caption's lines."""
    image = Image.open(path).convert("RGB")
    scale = min(HIGH / image.height, WIDE / image.width, 2.0)
    image = image.resize((round(image.width * scale), round(image.height * scale)))
    draw, lines = ImageDraw.Draw(image), [""]
    for word in caption.split():
        if draw.textlength(f"{lines[-1]} {word}", font=FONT) < WIDE - 45:
            lines[-1] += " " + word
        else:
            lines.append(word)
    return image, [line.strip() for line in lines]


def picture(tiles, mark, path):
    tiles = [tile(*t) for t in tiles]
    top = 10 + 25 * max(len(lines) for _, lines in tiles)
    canvas = Image.new("RGB", (len(tiles) * (WIDE + 10) - 10, top + max(i.height for i, _ in tiles)), "white")
    draw = ImageDraw.Draw(canvas)
    for k, (image, lines) in enumerate(tiles):
        x = k * (WIDE + 10)
        canvas.paste(image, (x, top))
        for row, line in enumerate(lines):
            draw.text((x + 38, 2 + 25 * row), line, "black", font=FONT)
    draw.rectangle((0, 0, 34, 26), fill="yellow")
    draw.text((3, 1), mark, "black", font=FONT)
    canvas.save(path, quality=88)


def views(page):
    """species -> [(photograph, its caption, {name of a drawing: (file, caption)})]"""
    out = {}
    for p in page:
        if p["left"]["cap"].startswith("Real"):
            drawn = {r["name"]: (r["src"], r["cap"]) for r in p["rights"]}
            out.setdefault(p["sp"], []).append((p["left"]["src"], p["left"]["cap"].removeprefix("Real: "), drawn))
    # Teak: the page shows its old photograph twice, beside ours at 120 and at 140 years.
    out["Teak"] = [v for k, v in enumerate(out["Teak"]) if v[0] not in {w[0] for w in out["Teak"][:k]}]
    return out


def main():
    rng = random.Random(24122026)
    with open(PAGE + "/index.html") as f:
        text = f.read()
    page, _ = json.JSONDecoder().raw_decode(text[text.index("const P=") + 8 :])
    seen = views(page)
    assert set(seen) == set(SCIENTIFIC)
    # A species with a pair of versions has its pair of seeds in the other batch.
    versions = [(sp, "Last time", "New 1") for sp in rng.sample(VERSIONS, len(VERSIONS))]
    seeds = {sp: (sp, "New 1", "New 2") for sp in rng.sample(list(SCIENTIFIC), len(SCIENTIFIC))}
    batches = [versions[:3], versions[3:]]
    for sp, one, _ in versions:
        batches[(sp, one, _) in batches[0]].append(seeds.pop(sp))
    for k, pair in enumerate(seeds.values()):
        batches[k % 2].append(pair)
    names = [a + b + c + d for a in "bdfghk" for b in "aeiou" for c in "lmnprst" for d in "aeiou"]
    names, key = iter(rng.sample(names, 16)), {}
    for b, batch in enumerate(batches, 1):
        rng.shuffle(batch)
        for sp, one, two in batch:
            name, first = next(names), rng.random() < 0.5
            both = [v for v in seen[sp] if one in v[2] and two in v[2]]
            marks = [rng.choice("ABCDEFGHJKLMNPRSTUVWXYZ") + rng.choice("23456789") for _ in both]
            order = (one, two) if first else (two, one)
            key[name] = {"species": sp, "batch": b, "marks": marks, "first": dict(zip("AB", order)), "second": dict(zip("BA", order))}
            for judge in ("first", "second"):
                folder = f"{OUT}/{judge}/{name}"
                os.makedirs(folder)
                with open(folder + "/sheet.txt", "w") as f:
                    f.write(f"Species: {sp} ({SCIENTIFIC[sp]}).\nPoints to compare:\n")
                    f.writelines(f"{k}. {point}\n" for k, point in enumerate(POINTS, 1))
                for k, (photograph, caption, drawn) in enumerate(both, 1):
                    shown = [(f"{PAGE}/{drawn[key[name][judge][x]][0]}", f"{x}. {drawn[key[name][judge][x]][1]}") for x in "AB"]
                    picture([(f"{PAGE}/{photograph}", f"PHOTOGRAPH. {caption}"), *shown], marks[k - 1], f"{folder}/{k:02}.jpg")
    with open(os.path.dirname(os.path.abspath(__file__)) + "/../../../scripts/tree-check/closer.md") as f:
        prompt = f.read()
    for judge in ("first", "second"):
        for b in (1, 2):
            items = [n for n, k in key.items() if k["batch"] == b]
            files = [f"{OUT}/{judge}/{n}/{x}" for n in items for x in ["sheet.txt"] + [f"{k + 1:02}.jpg" for k in range(len(key[n]["marks"]))]]
            told = prompt.replace("{n}", str(len(items))).replace("{items}", ", ".join(items))
            with open(f"{OUT}/{judge}-{b}.md", "w") as f:
                f.write(told.replace("{files}", "\n".join(files)))
    with open(KEY, "w") as f:
        json.dump(key, f, indent=1)


main()
