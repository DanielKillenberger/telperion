"""What the same leaf, or a stand's, would earn spread evenly within .13 of the height. even.py <folder>"""
import json, sys
import numpy as np
from catch import SEEDS
from balance import LEAF, full
for n in ("t-neither", "t-space", "t-control", "t-both"):
    v = []
    for s in SEEDS:
        b = [json.loads(l) for l in open(f"{sys.argv[1]}/{n}-{s}.books")][-5:]
        h, a, g = (np.mean([q[k] if k != "flows" else q[k][0] for q in b]) for k in ("h", "area", "flows"))
        L = a / (np.pi * (.13 * h) ** 2)
        f = lambda l: full(h, .96, .13, .13, l, .5, lambda z: 1 - .15 * z)
        v.append((L, g, f(L)[0], f(5)[0], f(8)[0], g - LEAF * a, f(L)[1], f(5)[1], f(8)[1]))
    print(n, "leaf a m2 %.1f | gross: now %.0f, spread evenly %.0f, at 5 %.0f, at 8 %.0f | left after leaf: %.0f, %.0f, %.0f, %.0f" % tuple(np.median(v, 0)))
