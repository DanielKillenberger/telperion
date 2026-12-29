"""Where a tree's carbon comes from and goes, by height, and what a full crown on its own ground could earn.
balance.py <folder> <name>... : traces and books <name>-<seed> of the last year, wood by age or a share with name=<share>:<gap>."""
import json, sys, warnings
import numpy as np
warnings.filterwarnings("ignore")
from catch import SEEDS, K, LAYERS, column, sky, wood_light
from lives import D
PMAX, HALF, LEAF = .4562, .095, .1332  # a beech leaf's gross at full light, its half light, and what a m2 with its roots costs a year (from the books)
STEPS = ((0, .3), (.3, .4), (.4, .5), (.5, .6), (.6, .7), (.7, .8), (.8, .9), (.9, 1.01))
SKY = [(r, s) for r, s in sky()]


def full(h, top, gap, own, lai, z0, hyd):
    """Gross and leaf-paid carbon of a crown that fills `own` of the height round the trunk evenly from z0 up."""
    zs = np.linspace(z0, 1, 41); zs = (zs[1:] + zs[:-1]) / 2
    rho, got = lai / (1 - z0), 0.
    for z in zs:
        light = 0.
        for x in (0., .7 * own):
            for ray, share in SKY:
                up, out = ray[2], np.hypot(*ray[:2])
                s = np.linspace(0, (1 - z) / up, 400)
                p = np.array([x, 0, z]) + s[:, None] * ray
                r = np.hypot(p[:, 0], p[:, 1]); d = s[1] - s[0]
                wood = ((r > gap) & (p[:, 2] < top) & (p[:, 2] > top / 2)).sum() * d * K * LAYERS / (top / 2)
                light += share * np.exp(-wood - K * rho * (r < own).sum() * d) / 2
        got += PMAX * light / (light + HALF) * hyd(z) * lai / len(zs)
    ground = np.pi * (own * h) ** 2
    return got * ground, (got - LEAF * lai) * ground


if __name__ == "__main__":
    for arg in sys.argv[2:]:
        name, _, wood = arg.partition("=")
        top, gap = map(float, wood.split(":")) if wood else (.96, .13)
        tab, whole, hits, years = [], [], [], []
        for s in SEEDS:
            p = f"{sys.argv[1]}/{name}-{s}"
            books = [json.loads(l) for l in open(p + ".books")]
            sinks = [json.loads(l) for l in open(p + ".books.sinks")]
            a = np.fromfile(p + ".seg", D)
            r = a[(a["y"] == a["y"].max()) & ((a["flags"].astype(int) & 1) > 0)]
            h = float(r["tz"].max()); b = books[-5:]
            stem = (r["flags"].astype(int) & 8) > 0
            z = (r["bz"] + r["tz"]) / 2 / h; x = np.hypot(r["bx"] + r["tx"], r["by"] + r["ty"]) / 2 / h
            grid = {}
            alone = np.array([grid.setdefault((q := (round(u, 2), round(v, 2))), wood_light(q[0], q[1], top, gap)) if l > 0 else 1. for u, v, l in zip(x, z, r["leaf"])])
            hyd = np.where(r["gtip"] > 0, r["gtip"], np.interp(z, [0, 1], [1, .85]))
            gross = r["leaf"] * PMAX * r["lmid"] / (r["lmid"] + HALF) * hyd
            cost = gross - r["gain"]
            side = ~stem
            rows = []
            for lo, hi in STEPS:
                i = (z >= lo) & (z < hi); L = r["leaf"][i].sum()
                rows.append((L, (r["leaf"] * r["lmid"])[i].sum(), (r["leaf"] * alone)[i].sum(), gross[i].sum(), cost[i & side].sum(), cost[i & stem].sum()))
            tab.append(rows)
            c, d = column(r, h, .1 * h), column(r, h, .13 * h)
            m = lambda f: np.mean([f(q) for q in b])
            whole.append((h, m(lambda q: q["area"]), d[1], c[0], d[0], m(lambda q: q["flows"][0]), m(lambda q: q["flows"][1]), m(lambda q: q["flows"][2] + q["flows"][3]), m(lambda q: q["flows"][4]),
                          m(lambda q: q["flows"][6]), np.mean([q["avail"] / max(sum(q["want"]), 1e-9) for q in sinks[-5:]]), sum(b[-1]["stock"]), m(lambda q: q["laid"][0]), m(lambda q: q["laid"][1])))
            years.append([(books[y - 1]["h"], books[y - 1]["area"] / (np.pi * (.13 * books[y - 1]["h"]) ** 2), books[y - 1]["flows"][0] / (np.pi * (.13 * books[y - 1]["h"]) ** 2), sum(books[y - 1]["laid"])) for y in (20, 40, 60, 80, 100)])
            try: hits.append(np.loadtxt(p + ".hit", ndmin=2))
            except OSError: pass
        w = np.median(whole, 0)
        print(f"\n== {name}: height {w[0]:.1f}, leaf {w[1]:.0f} m2, over .13 h {w[2]:.1f} a m2 | caught over .10 h {w[3]:.2f}, .13 h {w[4]:.2f}")
        print(f"   kgC a year: gross {w[5]:.1f}, upkeep {w[6]:.1f}, grown {w[7]:.1f}, thrown away {w[8]:.1f}, litter {w[9]:.1f} | paid of what shoots want {w[10]:.1f} times | wood {w[11]:.0f} kgC, laid on stem {w[12]:.1f}, branches {w[13]:.1f}")
        print("   years 20 40 60 80 100: height, leaf a m2 of .13 h, gross kgC a m2 of it, wood laid:", " | ".join("{:.1f} {:.1f} {:.2f} {:.1f}".format(*q) for q in np.median(years, 0)))
        if hits:
            q = [(len(v), v[:, 1].sum(), v[:, 2].sum(), v[:, 3].sum(), v[:, 4].sum()) for v in hits]
            print("   struck in 100 years: winters, limbs, metres, kgC, leaf m2:", np.round(np.median(q, 0), 1))
        t = np.median(tab, 0)
        print("   height: leaf m2, light on it, light the wood alone leaves | gross, cost of side wood and leaf, of stem, left")
        for (lo, hi), (L, l, al, g, cs, ct) in zip(STEPS, t):
            if L > .05 or ct > .01: print(f"   {lo:.1f}-{min(hi, 1):.1f}: {L:6.1f} {l/max(L,1e-9):.2f} {al/max(L,1e-9):.2f} | {g:6.2f} {cs:6.2f} {ct:6.2f} {g-cs-ct:6.2f}")
        hz = lambda z: 1 - .15 * z
        if wood or name.endswith("neither"):
            for lai in (3, 5, 8):
                print(f"   a full crown within .13 h, leaf {lai} a m2, gross and left after leaf, from .4 / .6 of the height up:", *("%.0f %.0f" % full(w[0], top, gap, .13, lai, z0, hz) for z0 in (.4, .6)), sep="  ")
