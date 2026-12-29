"""Where side shoots of limbs end. fates.py <readiness> <shootMax> <stepBranch> <prefix>..."""
import sys, numpy as np
from lives import load, limbs_of, T
rd, sm, step = map(float, sys.argv[1:4])
C = {f: i for i, f in enumerate("y ltip ptip ctip gtip v cap got pa lam rec drive h".split())}
per, births, ends, nominal, metres, exp_n = {}, [], {}, 0., 0., 0.
fates, limb_pa, flush, born_w = {}, [], [], []
trees = 0
for p in sys.argv[4:]:
    ys, ax, axis = load(p)
    trees += 1
    last = max(ys)
    limbs = limbs_of(ax)
    big = {k for k, a in limbs.items() if T(a) >= 2 and a["end"] is None}
    for b in big:
        a = ax[b]
        metres += T(a)
        limb_pa.append((a["born"], a["pa0"], a["stop"] or last))
        for r in a["yr"]:
            r = np.array(r)
            if r[C["got"]] > 0:
                lam = r[C["lam"]]
                al = lam / (1 - lam)
                vl = max(0, 1 - r[C["pa"]] - step) ** al
                nominal += rd * r[C["got"]] / sm
                exp_n += rd * r[C["got"]] / sm * vl
                flush.append((r[C["y"]] - a["born"], r[C["got"]], r[C["pa"]], r[C["ltip"]], r[C["v"]], r[C["gtip"]], r[C["got"]] / max(r[C["cap"]], 1e-9), r[C["rec"]]))
    for a in ax.values():
        if a["par"] not in big:
            continue
        t = T(a)
        rel = a["rec"] / ax[a["par"]]["rec"]
        pa_end = a["yr"][-1][C["pa"]] if a["yr"] else a["pa0"]
        if a["stop"] and a["why"] == "short":
            c = "clock" if pa_end > .97 else "born too weak"
        elif a["stop"]:
            c = "light at the tip"
        elif a["end"]:
            c = "shed while growing"
        else:
            c = "still growing"
        fates.setdefault(c, []).append((t, a["stop"] or a["end"] or last, a["born"], rel, a["pa0"], bool(a["end"]), np.mean([r[C["ltip"]] for r in a["yr"]] or [np.nan])))
        for r in a["yr"]:
            per.setdefault(int(r[0] - a["born"]), []).append(r + (rel,))
        born_w.append(rel)
n = sum(map(len, fates.values()))
print(f"{trees} trees, {metres:.0f} m of living limbs over 2 m; buds a metre at full vigour {nominal/metres:.2f}, after the limb's age {exp_n/metres:.2f}, born {n/metres:.2f}, of these weight {np.sum(born_w)/metres:.2f}; reach 1 m {sum(x[0]>=1 for v in fates.values() for x in v)/metres:.2f}, 0.3 m {sum(x[0]>=.3 for v in fates.values() for x in v)/metres:.2f}")
print("strength at birth quantiles", np.round(np.quantile(born_w, [.1, .25, .5, .75, .9]), 2))
L = np.array(limb_pa)
print("limbs: born year med %.0f, pa at birth med %.2f, tip stopped med %.0f" % tuple(np.median(L, 0)))
for c, v in sorted(fates.items(), key=lambda x: -len(x[1])):
    v = np.array(v, float)
    print("%-20s n %3d a metre %.2f  length med %.2f mean %.2f  >=1m %2d  years to end med %2.0f  strength med %.2f  pa at birth %.2f  shed later %2d  light at tip %.2f" % (c, len(v), len(v) / metres, np.median(v[:, 0]), v[:, 0].mean(), (v[:, 0] >= 1).sum(), np.median(v[:, 1] - v[:, 2]), np.median(v[:, 3]), np.median(v[:, 4]), v[:, 5].sum(), np.nanmean(v[:, 6])))
print("side shoots by years since birth: n  light  earned/due  pa  strength  age-vigour  water  paid  length grown")
for lo, hi in ((1, 1), (2, 2), (3, 4), (5, 7), (8, 11), (12, 16), (17, 22), (23, 30), (31, 45), (46, 70)):
    v = np.array([r for k in range(lo, hi + 1) for r in per.get(k, [])])
    if len(v):
        lam = v[:, C["lam"]]
        ag = np.clip(1 - v[:, C["pa"]], 0, 1) ** (lam / (1 - lam))
        print("%2d-%2d %5.0f  %.2f  %.2f  %.2f  %.2f  %.2f  %.2f  %.2f  %.3f" % (lo, hi, len(v) / (hi - lo + 1), v[:, 1].mean(), (v[:, 2] / v[:, 3]).mean(), v[:, C["pa"]].mean(), v[:, -1].mean(), ag.mean(), v[:, C["gtip"]].mean(), (v[:, C["got"]].sum() / v[:, C["cap"]].sum()), v[:, C["got"]].mean()))
fl = np.array(flush)
print("limb's own tip by its age: n light pa vigour water paid length")
for lo, hi in ((1, 5), (6, 10), (11, 20), (21, 30), (31, 45), (46, 70)):
    v = fl[(fl[:, 0] >= lo) & (fl[:, 0] <= hi)]
    if len(v):
        print("%2d-%2d %4d" % (lo, hi, len(v)), *np.round([v[:, 3].mean(), v[:, 2].mean(), v[:, 4].mean(), v[:, 5].mean(), v[:, 6].mean(), v[:, 1].mean()], 2))
