"""Scans beside our trees, both as points, at one scale and from one side.

  pictures.py <species.json> <band> <out.jpg> <row>...
  a row is `fit`, `unseen`, `start`, or <name>=<rows.json>

Near wood is dark and far wood pale. Trees are taken in the order of the split
and of the seeds the table is read at, never picked."""

import json
import os
import sys
from concurrent.futures import ProcessPoolExecutor

import numpy as np
from PIL import Image, ImageDraw, ImageFont

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from climb import GROW, SHOWN, WORK, Band, Grown, Y, held_small, subprocess  # noqa: E402

ACROSS, SCALE = 5, 20


def ours(species, point, seed, age):
    os.makedirs(WORK, exist_ok=True)
    stem = f"{WORK}/p{os.getpid()}"
    family = json.load(open(species["start"]))
    family["traits"]["form"].update({**species["fixed"], **point["rows"]})
    with open(stem + ".json", "w") as f:
        json.dump(family, f)
    call = [GROW, "ordinary", stem + ".json", str(seed), str(age), "--out", stem]
    subprocess.run(call, check=True, capture_output=True, preexec_fn=held_small)
    path = f"{stem}-{seed}-{age}.f32"
    p = Grown(path).points(seed)
    os.remove(path)
    os.remove(path[:-3] + "twig")
    return p


def drawn(job):
    species, what, wide, tall, title = job
    p = Y.ply(what) if isinstance(what, str) else ours(species, *what)
    foot = p[p[:, 2] < p[:, 2].min() + 1.5]
    p = p - [*np.median(foot[:, :2], 0), p[:, 2].min()]
    w, h = int(wide * SCALE), int(tall * SCALE)
    x, y = ((p[:, 0] + wide / 2) * SCALE).astype(int), (h - 1 - p[:, 2] * SCALE).astype(int)
    ok = (x >= 0) & (x < w) & (y >= 0) & (y < h)
    cell, deep = y[ok] * w + x[ok], p[ok, 1]
    near = np.full(w * h, np.inf)
    np.minimum.at(near, cell, deep)
    lo, hi = np.quantile(deep, (0.02, 0.98))
    grey = np.where(np.isfinite(near), 25 + 185 * np.clip((near - lo) / (hi - lo), 0, 1), 255)
    image = Image.fromarray(grey.reshape(h, w).astype(np.uint8))
    ImageDraw.Draw(image).text((8, 6), title, fill=0, font=ImageFont.load_default(20))
    return image


if __name__ == "__main__":
    species, band, out, *rows = json.load(open(sys.argv[1])), *sys.argv[2:]
    b = Band(species, next(b for b in species["bands"] if b["name"] == band))
    scans = {"fit": b.fit, "unseen": b.unseen}
    tall = 2 + max(t["tree"]["height"] for t in b.fit + b.unseen)
    wide, jobs = tall * 1.05, []
    for row in rows:
        name, _, path = row.partition("=")
        if row in scans:
            for t in scans[row][:: max(len(scans[row]) // ACROSS, 1)][:ACROSS]:
                cloud = f"{species['ply']}/{t['id']}.ply"
                jobs.append((species, cloud, wide, tall, f"scan, {row}, {t['tree']['height']:.0f} m"))
            continue
        point = json.load(open(path)) if path else {"rows": {}, "ages": species["start_ages"]}
        age = point["ages"][band]
        jobs += [(species, (point, s, age), wide, tall, f"ours, {name}, seed {s}, {age} years") for s in SHOWN[:ACROSS]]
    with ProcessPoolExecutor(2) as pool:
        images = list(pool.map(drawn, jobs))
    w, h = images[0].size
    sheet = Image.new("L", (w * ACROSS, h * -(-len(images) // ACROSS)), 255)
    for k, image in enumerate(images):
        sheet.paste(image, (k % ACROSS * w, k // ACROSS * h))
    sheet.save(out, quality=80)
    print(out, sheet.size)
