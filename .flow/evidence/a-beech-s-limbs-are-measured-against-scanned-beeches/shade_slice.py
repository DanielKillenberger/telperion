"""A slice two metres thick through a crown, seen from the side: where flat sprays would stack in layers. shade_slice.py <out> <seed> <case...>"""
import json, os, subprocess, sys
import numpy as np
import shade_try as T
import matplotlib; matplotlib.use("Agg"); import matplotlib.pyplot as plt; from matplotlib.collections import LineCollection
out, seed, *cases = sys.argv[1:]; arms = ("0:0", "1:0", "1:2"); fig, ax = plt.subplots(len(cases), 3, figsize=(18, 6.3 * len(cases)), squeeze=False)
for i, c in enumerate(cases):
    for x, arm in zip(ax[i], arms):
        k, t = arm.split(":"); rows, age = T.CASES[c]; st = f"{T.W}/sl"; json.dump({"traits": {"form": rows}}, open(st + ".json", "w"))
        subprocess.run([T.G, "european-beech", st + ".json", seed, str(age), "--out", st], check=True, capture_output=True, env=os.environ | {"TRY_SHADE": k, "TRY_TURN": t})
        g = T.C.Grown(f"{st}-{seed}-{age}.f32"); at, p = g.at, g.parent; at = at - [*np.median(at[:, :2], 0), 0]; q = np.flatnonzero((p >= 0) & (np.abs(at[:, 1]) < 1)); a, b = at[p[q]], at[q]
        z0 = .3 * at[:, 2].max(); x.add_collection(LineCollection(np.stack([a[:, [0, 2]], b[:, [0, 2]]], 1), linewidths=np.maximum(g.r1[q] * 2 * 72 * 5.6 / 10, .5), colors="#2b2622")); x.set_xlim(0, 10); x.set_ylim(z0, z0 + 10); x.set_aspect("equal"); x.set_title(f"{c}, shade {k}, turning {t}")
fig.tight_layout(); fig.savefig(out, dpi=55)
