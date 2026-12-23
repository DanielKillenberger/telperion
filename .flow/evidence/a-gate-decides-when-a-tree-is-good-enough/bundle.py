"""Lays out what a judge may see, and nothing else.

  python3 -I bundle.py <items.json> <drawn dir> <arm> <out dir> [--batch 10] [--seed 1] [--only a,b] [--reverse]
arm: informed | oneword | blind | nophotos | noclose | nonumbers | unified (part 2: real trees and trees with a brief)
     pairs (draft brief: ours beside the real plant at one stage; needs <drawn>/<item>/pairs.json, see pairs())
items.json lists item, species (pack id), claimed_age, claimed_phase, note, set; never the truth.
Writes <out>/<batch>/<item>/ and <out>/<batch>/PROMPT.md, and the marks and names to <out>.json,
which stands outside the folders a judge is given.
"""
import datetime, json, os, random, re, shutil, subprocess as sp, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from refs import least, supported

LETTERS = "ACDEFHJKLMNPRTUVWXY"


def stamp(source, target, mark):
    sp.run(["magick", source, "(", "-background", "#ffd400", "-fill", "black", "-font", "Liberation-Sans-Bold", "-pointsize", "30",
            f"label: {mark} ", ")", "-gravity", "NorthWest", "-geometry", "+0+0", "-composite", "-quality", "88", target], check=True)


def photos(pack_dir, target):
    tiles = []
    for slot in ("habit1", "habit2", "detail", "bark"):
        p = f"{pack_dir}/{slot}.jpg"
        tiles.append(p if os.path.exists(p) else "xc:gray50")
    sp.run(["magick", "montage", *tiles, "-tile", "2x2", "-geometry", "760x760+2+2", "-background", "gray20", "-quality", "88", target], check=True)


def pairs(item_dir, target):
    """Ours left, the real plant right, one row a part, from pairs.json: {part: {ours, ours_stage, real, stage, known_by, crop?}}.
    Paths start at this folder. stage is the real plant's age or size, known_by says how that is known; crop (WxH+X+Y) is of the photograph."""
    given, tiles = json.load(open(item_dir + "/pairs.json")), []
    for part in ("whole", "leaves", "trunk"):
        row = given.get(part, {})
        lacking = [k for k in ("ours", "ours_stage", "real", "stage", "known_by") if not row.get(k)]
        if lacking:
            raise SystemExit(f"{item_dir}/pairs.json: {part} lacks {', '.join(lacking)}")
        tiles.append("(")
        for path, crop, text in ((row["ours"], None, f"Ours, {part}: {row['ours_stage']}"),
                                 (row["real"], row.get("crop"), f"Real, {part}: {row['stage']}. Known by: {row['known_by']}")):
            tiles += ["(", f"{HERE}/{path}", *(["-crop", crop, "+repage"] if crop else []), "-resize", "700x700", "-background", "gray20", "-gravity", "center", "-extent", "700x700",
                      "(", "-size", "700x64", "-background", "gray90", "-fill", "black", "-font", "Liberation-Sans", "-pointsize", "22", f"caption:{text}", ")", "-append", "-bordercolor", "gray20", "-border", "3", "+gravity", ")"]
        tiles += ["+append", ")"]
    sp.run(["magick", *tiles, "-append", "-quality", "88", target], check=True)


def size(f, ends):
    unit, k = ("m", 1) if (f.get("high") or f.get("low")) >= 1 else ("cm", 100)
    low, high = (f"{f[e] * k:.3g}" if e in ends else None for e in ("low", "high"))
    return f"{low} to {high} {unit}" if low and high and low != high else f"up to {high} {unit}" if high else f"{low} {unit} or more"


NAMES = {"height_m": "height", "spread_m": "spread", "trunk_diameter_m": "trunk thickness", "leaf_length_m": "leaf blade length", "leaflet_length_m": "leaflet length",
         "leaf_total_length_m": "length of the whole compound leaf", "leaf_form": "leaf", "flower_time": "flowers", "flower_look": "flower", "fruit_look": "fruit",
         "evergreen": "evergreen or not", "habit": "habit", "bark": "bark", "height_at_age_m": "height at an age"}


def sheet(pack, item, name, measured=None):
    """The facts, with every number that its own quote does not support left out."""
    day = datetime.date(2026, 12, 21) + datetime.timedelta(days=round(item["claimed_phase"] * 365.25))
    out = [f"Item {name}", f"Sold as: {pack['scientific']} ({pack['common']}), {item['claimed_age']} years old",
           f"Date shown: about {day.day} {day:%B}, northern hemisphere", "", "Published sources say:"]
    for f in pack["facts"]:
        if f.get("quote_found") is False:
            continue
        if "value" in f and f.get("low") is None:
            when = f" (months {', '.join(map(str, f['months']))}, {f.get('hemisphere', 'north')})" if f.get("months") else ""
            out.append(f"- {NAMES.get(f['what'], f['what'])}: {f['value']}{when}")
        else:
            f = f | {"low": f["high"], "high": None} if least(f) else f
            ends = [k for k in ("low", "high") if f.get(k) and supported(f[k], f["quote"])]
            if ends:
                out.append(f"- {NAMES.get(f['what'], f['what'])}: {size(f, ends)} ({f.get('context', '')})")
    if not pack["facts"]:
        out = out[:3]
    out += ["", "How to recognise it:"] * bool(pack["diagnostic"]) + [f"- {d}" for d in pack["diagnostic"]]
    if pack.get("conflicts"):
        out += ["", f"Where sources disagree: {pack['conflicts']}"]
    if measured:
        s = measured["seeds"]
        row = lambda label, key, k, unit: f"- {label}: " + ", ".join(f"{(x[key] or 0) * k:.3g}" if x.get(key) else "not measured" for x in s) + f" {unit}"
        out += ["", "Measured on the drawn trees, specimens 1, 2, 3:", row("height", "height_m", 1, "m"), row("spread", "crown_width_m", 1, "m"),
                row("trunk thickness at 1.3 m", "dbh_m", 100, "cm"), row("typical blade or leaflet length", "leaf_length_m", 100, "cm")]
    if item.get("note"):
        out += ["", "Note sent in by the tree's maker, a stranger: " + item["note"]]
    return "\n".join(out) + "\n"


def imaginary(item, name, pack, measured):
    """The sheet of a tree with a maker's brief. Facts of a real species follow where it is based on one."""
    day = datetime.date(2026, 12, 21) + datetime.timedelta(days=round(item["claimed_phase"] * 365.25))
    head = [f"Item {name}", f"Sold as: {item['name']}, {item['claimed_age']:.0f} years old", f"Date shown: about {day.day} {day:%B}, northern hemisphere", "",
            "The maker's brief, written before the tree was made: " + item["brief"]]
    rest = sheet(pack or {"scientific": "", "common": "", "facts": [], "diagnostic": []}, item, name, measured).split("\n")[3:]
    text = "\n".join(rest)
    if not pack:
        text = "\n" + text[text.index("Measured on"):]
    return "\n".join(head) + "\n" + text


def batches(items, size, rng):
    """Even batches, no species twice in one."""
    n = max(1, round(len(items) / size))
    for _ in range(9999):
        rng.shuffle(items)
        got = [items[k::n] for k in range(n)]
        if all(len({i["species"] for i in b}) == len(b) for b in got):
            return got
    raise SystemExit("no order keeps a species out of a batch twice")


def main():
    args = sys.argv[1:]
    opt = lambda k, d: args[args.index(k) + 1] if k in args else d
    items, drawn, arm, out = json.load(open(args[0])), args[1], args[2], args[3]
    only = opt("--only", "")
    items = [i for i in items if not only or i["item"] in only.split(",")]
    rng = random.Random(f"{arm.replace('nophotos', 'informed').replace('nocard', 'informed').replace('nopack', 'informed').replace('noclose', 'informed').replace('nonumbers', 'informed').replace('oneword', 'informed')}-{opt('--seed', '1')}")
    brief = open(f"{HERE}/briefs/{'owner-bar-draft' if arm.split('-')[0] == 'pairs' else arm.split('-')[0] if arm.split('-')[0] in ('oneword', 'blind', 'unified') else 'informed'}.md").read()
    brief = re.sub(r"\A<!--.*?-->\n", "", brief, flags=re.S)  # a note to us, not to the judge
    if arm.split("-")[0] in ("nophotos", "nopack"):
        brief = "\n".join(l for l in brief.split("\n") if not l.startswith("- `photos.jpg`")).replace("four pictures", "three pictures").replace("whole, close, card, photos", "whole, close, card").replace("K4 T9 B2 R7", "K4 T9 B2")
    if arm.split("-")[0] == "nocard":  # the trees alone, while the card painter is being mended
        brief = "\n".join(l for l in brief.split("\n") if not l.startswith(("- `photos.jpg`", "- `card.jpg`", "P the card")))
        for old, new in (("four pictures", "two pictures"), ("whole, close, card, photos", "whole, close"), ("K4 T9 B2 R7", "K4 T9"), (", with nothing broken, and the card does it justice", ", with nothing broken")):
            assert old in brief, old
            brief = brief.replace(old, new)
    if arm == "nopack":
        brief = brief.replace(", what published sources say about the species, and what was measured", ", and what was measured").replace("The photographs and facts were collected by an assistant. Allow for a clipped, crowded or young plant in a photograph. If a photograph or a fact contradicts what you know of the species and the verdict hangs on it, say `unsure` and name the conflict.", "Judge by what you know of the species.")
    if arm == "noclose":
        brief = "\n".join(l for l in brief.split("\n") if not l.startswith("- `close.jpg`")).replace("four pictures", "three pictures").replace("whole, close, card, photos", "whole, card, photos").replace("K4 T9 B2 R7", "K4 T9 B2")
    if arm == "nonumbers":
        brief = brief.replace(", and what was measured on the three drawn specimens", "").replace("shown at, what", "shown at, and what")
    shown = {"blind": ["whole", "close"], "nophotos": ["whole", "close", "card"], "nocard": ["whole", "close"], "nopack": ["whole", "close", "card"], "noclose": ["whole", "card", "photos"], "pairs": ["whole", "close", "pairs", "card"]}.get(arm.split("-")[0], ["whole", "close", "card", "photos"])
    names = [f"{a}{b}{c}{d}" for a in "bdfgklmnprst" for b in "aeiou" for c in "bdgklmnprstvz" for d in "aeiou"]
    rng2 = random.Random(f"names-{out}-{opt('--seed', '1')}")
    rng2.shuffle(names)
    held = {}
    for b, group in enumerate(batches(items, int(opt("--batch", "10")), rng)):
        if "--reverse" in args:
            group = group[::-1]
        order = []
        for i in group:
            name = names.pop()
            folder = f"{out}/{b}/{name}"
            os.makedirs(folder)
            real = i.get("pack") if "brief" in i else i["species"]
            pack_dir = f"{HERE}/raw/packs/{real or 0:03d}"
            pack = json.load(open(pack_dir + "/checked.json")) if real else None
            marks = []
            for picture in shown:
                if picture == "photos" and not real:
                    continue
                mark = rng2.choice(LETTERS) + rng2.choice("23456789")
                marks.append(mark)
                source = f"{drawn}/{i['item']}/{picture}.jpg"
                if picture == "photos":
                    source = f"{folder}/p.jpg"
                    photos(pack_dir, source)
                if picture == "pairs":
                    source = f"{folder}/p.jpg"
                    pairs(f"{drawn}/{i['item']}", source)
                stamp(source, f"{folder}/{picture}.jpg", mark)
                if picture in ("photos", "pairs"):
                    os.remove(source)
            if not arm.startswith("blind"):
                measured = json.load(open(f"{drawn}/{i['item']}/numbers.json")) if arm not in ("nonumbers", "oneword") else None
                if arm == "nopack":
                    pack = pack | {"facts": [], "diagnostic": [], "conflicts": ""}
                open(folder + "/sheet.txt", "w").write(imaginary(i, name, pack, measured) if "brief" in i else sheet(pack, i, name, measured))
            held[name] = {"item": i["item"], "marks": marks, "batch": b}
            order.append(name)
        text = brief.replace("{n}", str(len(order))).replace("{folder}", os.path.relpath(f"{out}/{b}", HERE + "/../../..")).replace("{items}", ", ".join(order))
        open(f"{out}/{b}.md", "w").write(text)
    json.dump(held, open(out + ".json", "w"), indent=1)
    print(arm, {b: sum(h["batch"] == b for h in held.values()) for b in {h["batch"] for h in held.values()}})


if __name__ == "__main__":
    main()
