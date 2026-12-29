"""The light over a tree's gap that its crown catches, and where its limbs end.
catch.py <folder> <name>=<wood's height>... : traces <name>-<seed> of the last year, gap 0.1 of the height."""
import sys, numpy as np
from lives import D, load, limbs_of, T
K, CELL, GAP, LAYERS = .52, .5, .1, 5.
SEEDS = (4, 104, 504)


def sky():
    c = lambda d: (np.sin(np.radians(d)) ** 2 * .5 + 2 / 3 * np.sin(np.radians(d)) ** 3) / (7 / 6)
    out = [(np.array([0, 0, 1.]), c(90) - c(75))]
    for e, turn, s in ((60, 0, (c(75) - c(45)) / 4), (30, 45, (c(45) - c(0)) / 4)):
        for k in range(4):
            a, e_ = np.radians(turn + 90 * k), np.radians(e)
            out.append((np.array([np.cos(e_) * np.cos(a), np.cos(e_) * np.sin(a), np.sin(e_)]), s))
    return out


def wood_light(x, z, top, gap=GAP, base=.5):
    """Light the wood alone leaves at `x` from the trunk and `z` up, all as shares of the tree's height."""
    n = 0.
    for ray, share in sky():
        s = np.linspace(0, max(top - z, 0) / ray[2], 4001) if z < top else np.zeros(1)
        p = np.array([x, 0, z]) + s[:, None] * ray
        leaf = (np.hypot(p[:, 0], p[:, 1]) > gap) & (p[:, 2] > base * top) & (p[:, 2] < top)
        way = leaf.mean() * (s[-1]) * ray[2] / (top * (1 - base))
        n += share * np.exp(-K * LAYERS * way / ray[2])
    return n


def column(r, h, gap):
    """Leaf over ground in half-metre columns: caught of the light straight down over the gap, and over the crown's own columns."""
    a = r["leaf"] > 0
    m = np.stack([(r["bx"] + r["tx"]) / 2, (r["by"] + r["ty"]) / 2], 1)[a].astype(float)
    n = 80
    g = np.zeros((2 * n, 2 * n))
    f = m / CELL + n
    i = np.floor(f).astype(int); t = f - i
    for dx in (0, 1):
        for dy in (0, 1):
            np.add.at(g, (i[:, 0] + dx, i[:, 1] + dy), r["leaf"][a] * (t[:, 0] if dx else 1 - t[:, 0]) * (t[:, 1] if dy else 1 - t[:, 1]) / CELL ** 2)
    x = (np.arange(2 * n) - n) * CELL
    d = np.hypot(*np.meshgrid(x, x, indexing="ij"))
    c = 1 - np.exp(-K * g)
    inn = d <= gap
    return c[inn].mean(), g[inn].mean(), (c > .1)[inn].mean(), (g > .1).sum() * CELL ** 2, c.sum() * CELL ** 2


if __name__ == "__main__":
    print("light the wood alone leaves, by height (rows) and distance from the trunk (0, .08, .12, .2, .3 of the height)")
    for top in (.5, .6, .9):
        print(" wood", top, " ".join(f"| {z:.1f}: " + " ".join(f"{wood_light(x, z, top):.2f}" for x in (0, .08, .12, .2, .3)) for z in (.3, .4, .5, .6, .8, .95)))
    for arg in sys.argv[2:]:
        name, top = arg.split("="); top = float(top)
        got, ends, leaf, wood, far = [], [], [], [], []
        for s in SEEDS:
            ys, ax, axis = load(f"{sys.argv[1]}/{name}-{s}")
            last = max(ys); r = ys[last]; r = r[(r["flags"].astype(int) & 1) > 0]
            h = float(r["tz"].max()); gap = GAP * h
            c = column(r, h, gap)
            got.append((h, r["leaf"].sum(), r["leaf"].sum() / (np.pi * gap ** 2)) + c)
            m = np.stack([(r["bx"] + r["tx"]) / 2, (r["by"] + r["ty"]) / 2, (r["bz"] + r["tz"]) / 2], 1)
            d = np.hypot(m[:, 0], m[:, 1])
            income = np.where(r["leaf"] > 0, r["gain"], 0)
            leaf += [(z / h, q / h, a, l * a) for z, q, a, l in zip(m[:, 2], d, r["leaf"], r["lmid"]) if a > 0]
            stem = (r["flags"].astype(int) & 8) > 0
            v = r["sec"] * r["len"]
            wood.append(v[~stem & (d > gap)].sum() / v[~stem].sum())
            # Every metre of limb axis laid down beyond the year's gap: was the wood as high as that then?
            for y, w in ys.items():
                q = w[(w["birth"] == y) & ((w["flags"].astype(int) & 1) > 0) & ((w["flags"].astype(int) & 8) == 0)]
                hy = float(w["h"][0])
                b = np.hypot(q["tx"], q["ty"]) > GAP * hy
                far.append((q["len"][b].sum(), q["len"][b & (q["tz"] > top * hy)].sum(), q["len"].sum()))
            print(f"  seed {s}: side shade makes apical control {[round(float(ys[y]['lam'][0]), 2) for y in (20, 60, 100)]}; caught over a dominant's own ground, .13 of the height: {column(r, h, .13 * h)[0]:.2f}")
            now = {int(k): i for i, k in enumerate(r["k"])}
            for a in limbs_of(ax).values():
                if a["end"] is None and T(a) >= 2 and a["segs"][-1] in now:
                    q = r[now[a["segs"][-1]]]
                    ends.append((q["tz"] / h, np.hypot(q["tx"], q["ty"]) / h, q["ltip"], (a["yr"][-1][2] / a["yr"][-1][3]) if a["yr"] else np.nan, a["stop"] is None, T(a), np.degrees(np.arctan2(q["tz"] - a["z"], max(np.hypot(q["tx"], q["ty"]), .1)))))
        g = np.median(np.array(got), 0)
        print(f"\n{name}: height {g[0]:.1f}, leaf {g[1]:.0f} m2 = {g[2]:.1f} over the gap's ground | straight down, caught over the gap {g[3]:.2f}, leaf standing over it {g[4]:.1f}, gap with any leaf {g[5]:.2f} | crown covers {g[6]:.0f} m2 (gap {np.pi*(GAP*g[0])**2:.0f}), catches as much as {g[7]:.0f} m2 closed | limb wood beyond the gap {np.median(wood):.2f}")
        far = np.sum(far, 0)
        print(f"  side wood grown beyond the gap of its year: {far[0]/far[2]:.2f} of all, of that above the wood's top {far[1]/far[0]:.2f}")
        L, E = np.array(leaf), np.array(ends, float)
        print(" height | leaf share in, out | light on leaf in, out | limb ends in, out: n, light, earned/due, still growing | reach med, max | rise deg")
        for lo, hi in ((0, .3), (.3, .45), (.45, .6), (.6, .75), (.75, .9), (.9, 1.01)):
            a = (L[:, 0] >= lo) & (L[:, 0] < hi); o = L[:, 1] > GAP
            e = (E[:, 0] >= lo) & (E[:, 0] < hi); p = E[:, 1] > GAP
            f = lambda q: f"{q.sum():3d} {np.nanmean(E[q, 2]):.2f} {np.nanmean(E[q, 3]):.1f} {E[q, 4].mean():.2f}" if q.any() else "  0"
            w = lambda q: L[q, 3].sum() / max(L[q, 2].sum(), 1e-9)
            print(f" {lo:.2f}-{hi:.2f} | {L[a & ~o, 2].sum()/L[:, 2].sum():.2f} {L[a & o, 2].sum()/L[:, 2].sum():.2f} | {w(a & ~o):.2f} {w(a & o):.2f} | {f(e & ~p)} , {f(e & p)} | " + (f"{np.median(E[e, 1]):.2f} {E[e, 1].max():.2f} | {np.median(E[e, 6]):.0f}" if e.any() else ""))
        o = L[:, 1] > GAP
        print(f" all leaf beyond the gap {L[o, 2].sum()/L[:, 2].sum():.2f}, its light {L[o, 3].sum()/L[o, 2].sum():.2f} against {L[~o, 3].sum()/L[~o, 2].sum():.2f} inside")
