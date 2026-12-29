"""Living tips by decade: how many, what light, vigour, and what of the possible length the carbon paid. tips.py <folder> <name>..."""
import sys
import numpy as np
from catch import SEEDS
from lives import D
for name in sys.argv[2:]:
    out = {}
    for s in SEEDS:
        a = np.fromfile(f"{sys.argv[1]}/{name}-{s}.seg", D)
        for y in (40, 60, 80, 100):
            r = a[a["y"] == y]; f = r["flags"].astype(int); h = float(r["h"][0])
            new = {int(k): float(l) for k, l, g in zip(r["pk"], r["len"], f) if g & 16 and not g & 4}
            t = r[((f & 4) > 0) & (r["cap"] > 0) & (r["ptip"] > r["ctip"])]
            got = np.array([new.get(int(k), 0.) for k in t["k"]])
            up = t["tz"] > .6 * h
            q = lambda i: (i.sum(), t["ltip"][i].mean(), t["v"][i].mean(), (got[i] > 0).mean(), 100 * t["cap"][i].mean(), 100 * got[i][got[i] > 0].mean() if (got[i] > 0).any() else 0)
            leaf = r["leaf"]; own = np.pi * (.13 * h) ** 2
            tips = q(up & (t["order"] > 0))
            out.setdefault(y, []).append((h, leaf.sum() / own, r["leaf"][r["birth"] == y].sum() / max(leaf.sum(), 1e-9)) + tips + (len(t),))
    print(f"\n{name}: years | height, leaf a m2, share on new shoots | side tips over .6 of the height: n, light, vigour, share that grew, possible cm, cm of those that grew | all tips")
    for y, v in out.items():
        m = np.median(v, 0); print(f"  {y:3} | {m[0]:.1f} {m[1]:.1f} {m[2]:.2f} | {m[3]:.0f} {m[4]:.2f} {m[5]:.2f} {m[6]:.2f} {m[7]:.0f} {m[8]:.1f} | {m[9]:.0f}")
