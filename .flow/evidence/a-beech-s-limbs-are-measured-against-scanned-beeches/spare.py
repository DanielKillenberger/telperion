"""What is left of a year's gross after upkeep, the year's leaves and the rings that replace old sapwood, by age. spare.py <folder> <name>..."""
import sys
import numpy as np
from catch import SEEDS
from lives import D
PMAX, HALF = .4562, .095
for name in sys.argv[2:]:
    v = []
    for s in SEEDS:
        a = np.fromfile(f"{sys.argv[1]}/{name}-{s}.seg", D)
        row = []
        for y in (20, 30, 40, 50, 60, 80, 100):
            r = a[(a["y"] == y) & ((a["flags"].astype(int) & 5) == 5)]
            g = (r["leaf"] * PMAX * r["lmid"] / (r["lmid"] + HALF) * np.where(r["gtip"] > 0, r["gtip"], .9)).sum()
            stem = (r["flags"].astype(int) & 8) > 0
            low = (r["bz"] + r["tz"]) / 2 < .5 * r["h"][0]
            row.append((r["h"][0], r["leaf"].sum(), g, r["gain"].sum() / g, -r["gain"][stem].sum() / g, r["gain"][~stem & low].sum() / g))
        v.append(row)
    print(name, "years 20 30 40 50 60 80 100: height, leaf m2, gross kgC | shares of gross: left, stem's cost, left by side wood under half height")
    print("  " + "\n  ".join("{:.0f} m, {:.0f}, {:.0f} | {:.2f} {:.2f} {:.2f}".format(*q) for q in np.median(v, 0)))
