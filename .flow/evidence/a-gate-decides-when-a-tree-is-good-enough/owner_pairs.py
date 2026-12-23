"""Pictures of the owner's matched pairs: ours left, the real plant right, same height, one subject a picture.

  python3 -I owner_pairs.py <pairs.json> <owner_list.json> <ours dir> <real dir> <out dir> [tNN ...]
pairs.json: {"13": {"whole": {"ours": crop, "real": crop, "aspect": width/height}, "leaves": {...}, "bark": {...}}};
a crop is "WxH+X+Y" in the source's pixels, or "" for the middle at the row's aspect.
Writes NNa..NNf.webp (whole, leaves, trunk; ours then real), NNs.webp (the other specimens) and NNk.webp (card).
Nothing is enlarged: a side under 900 px stops the run.
"""
import json, os, subprocess as sp, sys

pairs, trees = json.load(open(sys.argv[1])), json.load(open(sys.argv[2]))
ours, real, out = sys.argv[3:6]
os.makedirs(out, exist_ok=True)
SIDE, ROOM = 1000, 625  # px of a side, KB of one tree on average: nine trees stay under 5.8 MB


def size(path, *more):
    return tuple(map(int, sp.run(["magick", path, *more, "-format", "%w %h", "info:"], check=True, capture_output=True, text=True).stdout.split()))


def picture(source, crop, aspect, target, quality):
    cut = ["-crop", crop, "+repage"] if crop else []
    w, h = size(source, *cut)
    fit = (round(min(w, h * aspect)), round(min(h, w / aspect)))
    if min(fit) < 900:
        raise SystemExit(f"{source}: only {fit} px after the crop")
    short = min(SIDE, *fit)
    to = (round(short * max(1, aspect)), round(short * max(1, 1 / aspect)))
    sp.run(["magick", source, *cut, "-gravity", "center", "-extent", f"{fit[0]}x{fit[1]}", "-resize", f"{to[0]}x{to[1]}!", "-quality", str(quality),
            "-define", "webp:method=6", target], check=True)


def draw(key, rows, e, quality):
    for (row, spec), (a, b) in zip(((r, rows[r]) for r in ("whole", "leaves", "bark")), ("ab", "cd", "ef")):
        aspect = spec.get("aspect", 1)
        picture(f"{ours}/{key}-{row}.png", spec.get("ours", ""), aspect, f"{out}/{key}{a}.webp", quality)
        if os.path.exists(f"{real}/{key}-{row}.jpg"):
            picture(f"{real}/{key}-{row}.jpg", spec.get("real", ""), aspect, f"{out}/{key}{b}.webp", quality)
    raw = f"{e['drawn']}/{e['item']}/raw"
    sp.run(["magick", *[f"{raw}/t{k}.png" for k in (0, 2, 3)], "-resize", "520x520", "+append", "-quality", str(quality - 6), f"{out}/{key}s.webp"], check=True)
    sp.run(["magick", f"{e['drawn']}/{e['item']}/card.jpg", "-resize", "512x512>", "-quality", "66", f"{out}/{key}k.webp"], check=True)
    return sum(os.path.getsize(f"{out}/{f}") for f in os.listdir(out) if f.startswith(key)) // 1024


keys = sys.argv[6:] or list(pairs)
for quality in range(74, 30, -4):  # one quality for the part, the best that fits
    sizes = [draw(k, pairs[k], trees[int(k) - 1], quality) for k in keys]
    if sum(sizes) <= ROOM * len(keys):
        break
print("quality", quality, dict(zip(keys, sizes)), "KB")
