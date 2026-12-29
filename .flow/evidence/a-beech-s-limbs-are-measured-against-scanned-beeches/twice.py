"""If a shoot's vigour were counted once in the sharing of carbon: who gains, who loses, on trees as they grew.
A shoot grows got = scale * light * vigour * cap, and cap holds vigour already. Counted once, got' = c * got / vigour,
with c such that the year's new axis length stays the same, and no shoot past its cap.
twice.py <beech_wood binary> <scratch folder>"""
import os, subprocess, sys
from concurrent.futures import ProcessPoolExecutor
import numpy as np
from lives import D
B, O = sys.argv[1], sys.argv[2] + "/"
AGE = {"european-beech": 40, "weeping-willow": 51, "ordinary": 40, "silver-birch": 40, "scots-pine": 76, "telperion": 82,
       "laurelin": 80, "yoshino-cherry": 40, "norway-spruce": 40, "oregon-white-oak": 40, "japanese-maple": 48, "date-palm": 40}


def one(n):
    rows = []
    for s in (4, 304):
        p = f"{O}t-{n}-{s}"
        if os.path.exists(p + ".seg"): os.remove(p + ".seg")
        open(p + ".json", "w").write("{}")
        g = subprocess.run([B, n, p + ".json", str(s), str(AGE[n])], capture_output=True, text=True, env=os.environ | {"TRY_TRACE": p})
        if g.returncode: return n, g.stderr[-150:]
        a = np.fromfile(p + ".seg", D)
        for y in range(AGE[n] // 2, AGE[n] + 1):
            r = a[a["y"] == y]; fl = r["flags"].astype(int)
            new = {int(k): float(l) for k, l, f in zip(r["pk"], r["len"], fl) if f & 16 and not f & 4}
            for q in r[(fl & 4) > 0]:
                g_ = new.get(int(q["k"]))
                if g_: rows.append((s * 1000 + y, min(q["order"], 3), q["v"], q["cap"], g_, q["pa"]))
        for e in (".seg", ".pull", ".json"):
            if os.path.exists(p + e): os.remove(p + e)
    v = np.array(rows, float)
    if not len(v): return n, None
    out = np.zeros(len(v))
    for y in np.unique(v[:, 0]):
        i = v[:, 0] == y
        w, cap, got = v[i, 4] / np.maximum(v[i, 2], 1e-3), v[i, 3], v[i, 4]
        lo, hi = 0., 50.
        for _ in range(50):
            c = (lo + hi) / 2
            lo, hi = (c, hi) if np.minimum(c * w, cap).sum() < got.sum() else (lo, c)
        out[i] = np.minimum(lo * w, cap)
    paid = v[:, 4].sum() / v[:, 3].sum()
    return n, paid, [(int((v[:, 1] == o).sum()), v[v[:, 1] == o, 2].mean(), out[v[:, 1] == o].sum() / v[v[:, 1] == o, 4].sum()) if (v[:, 1] == o).any() else None for o in range(4)]


if __name__ == "__main__":
    print("later half of life, two trees: paid share of possible growth | by order: tips, vigour, growth if counted once over now")
    with ProcessPoolExecutor(3) as pool:
        for x in pool.map(one, AGE):
            if len(x) == 2: print(x[0], x[1] or "nothing grew"); continue
            print(f"{x[0]:18} {AGE[x[0]]:3} {x[1]:.2f} | " + " | ".join(f"{q[0]:5d} {q[1]:.2f} x{q[2]:.2f}" if q else "-" for q in x[2]))
