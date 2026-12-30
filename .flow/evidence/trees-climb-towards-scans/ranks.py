"""Does the score rank what the eye has ranked? No climb, only scoring.

  ranks.py <species.json> <scan id,...> <name>=<rows.json>...

Today's preset and each set of rows at the climb's eight proof seeds, and the
named scans as if they were ours, against the scans the climb is fitted to. A
scan has no leaf and no twig of its own, so it is not asked for those limits.
Run it after every change of the score, before the next climb."""

import json
import os
import sys
from concurrent.futures import ProcessPoolExecutor

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import climb as C  # noqa: E402
import limits as L  # noqa: E402
from measure import FAMILIES, sized  # noqa: E402

SEEDS = range(21, 29)


def named(species, bands, ids):
    """The scans asked for, each in the band its trunk is nearest to: one may
    stand just outside every band and still be the picture that was judged."""
    out = [[] for _ in bands]
    for i in ids:
        tree = sized(json.load(open(f"{species['read']}/scan-{i}.json")))
        trunk = tree["tree"]["breast"]
        off = [max(b["trunk"][0] - trunk, trunk - b["trunk"][1], 0) for b in species["bands"]]
        out[int(np.argmin(off))].append(tree)
    return out


def row(name, species, bands, sets):
    """`sets` holds one set of trees a band, None where there is none."""
    scores = []
    for b, trees in zip(bands, sets):
        if not trees:
            continue
        loss, by = b.loss(trees, more=species.get("more", ()))
        ours = "held" in trees[0]
        short, over = b.short(trees), L.over(trees, b.most) if ours else 0.0
        scores.append(C.FAR + short + over if short + over else loss + (L.bare(trees, b.least) if ours else 0))
        middle = lambda f: np.median([t["figures"][f][0] for t in trees])
        high = [t["tree"]["height"] for t in trees]
        print(
            f"{name:14}{b.name:7}{len(trees):3}{scores[-1]:7.2f}{loss:7.2f}{short:7.2f}{over:6.2f}"
            f"{min(high):7.1f}{np.median(high):6.1f}" + "".join(f"{middle(f):7.1f}" for f in FAMILIES["bole"])
            + f"{by.get('bole', np.nan):7.2f}",
            flush=True,
        )
    return float(np.mean(scores))


if __name__ == "__main__":
    path, ids, *rest = sys.argv[1:]
    species = json.load(open(path))
    bands = [C.Band(species, b) for b in species["bands"]]
    sets = {"today": {"rows": {}, "ages": species["start_ages"]}}
    sets |= {n: json.load(open(f)) for n, f in (r.split("=") for r in rest)}
    told = {}
    with ProcessPoolExecutor(species.get("workers", 2)) as pool:
        C.limited(species, bands, pool)
        print(f"{'':14}{'':7}{'n':>3}{'score':>7}{'gap':>7}{'short':>7}{'over':>6}{'least':>7}{'high':>6}{'bole':>7}{'limb':>7}{'gap':>7}")
        for name, point in sets.items():
            trees = list(pool.map(C.tree_job, C.jobs_of(species, bands, point, SEEDS)))
            cut = [[t for t in trees[k * 8 : k * 8 + 8] if t] for k in range(len(bands))]
            told[name] = row(name, species, bands, cut)
    asked = ids.split(",") if ids != "-" else []
    for name, cut in (("scans named", named(species, bands, asked)), ("scans unread", [b.unseen for b in bands])):
        if any(cut):
            told[name] = row(name, species, bands, cut)
    print("best first:", ", ".join(f"{n} {s:.2f}" for n, s in sorted(told.items(), key=lambda t: t[1])))
