"""Which part of the age stops births, and what turns a limb's line. turns.py <prefix>..."""
import sys, numpy as np
from lives import load, limbs_of, T
rd, sm, step = 1.5803, .8322, .228
PD = np.dtype([("k", "<u8"), ("y", "<f4"), ("trop", "<f4", 3), ("light", "<f4", 3), ("chance", "<f4", 3), ("h", "<f4", 3)])
acc = {}; barred = tot = 0.; parts = []
turn = {k: [] for k in ("trop", "light", "chance", "all three", "weight and wood", "joint to a side shoot", "joint on the axis")}
takeover = []; netpm = {k: [] for k in ("trop", "light", "chance", "weight and wood")}
for p in sys.argv[1:]:
    ys, ax, axis = load(p); last = max(ys)
    limbs = limbs_of(ax); big = [k for k, a in limbs.items() if T(a) >= 2 and a["end"] is None]
    pull = {(int(r["k"]), int(r["y"])): r for r in np.fromfile(p + ".pull", PD)}
    head = {}
    for y, r in ys.items():
        h = np.stack([r["tx"] - r["bx"], r["ty"] - r["by"], r["tz"] - r["bz"]], 1).astype(float)
        h /= np.maximum(np.linalg.norm(h, axis=1), 1e-9)[:, None]
        for k, v in zip(r["k"].tolist(), h): head.setdefault(k, []).append((y, v))
    for b in big:
        a = ax[b]; birth = a["pa0"]
        for r in a["yr"]:
            y, pa, lam, got = r[0], r[8], r[9], r[7]
            if got <= 0: continue
            al = lam / (1 - lam); n = rd * got / sm; v = lambda q: max(0., 1 - q) ** al
            tot += got; barred += got * (pa + step >= 1)
            lead = birth - step; own = pa - birth
            for nm, q in (("as it is", pa + step), ("leader's age not passed on", pa + step - lead), ("no step limb to side shoot", pa), ("limb does not age", birth + step), ("no step trunk to limb", pa)):
                acc[nm] = acc.get(nm, 0) + n * v(q)
            acc["buds at full vigour"] = acc.get("buds at full vigour", 0) + n
            parts.append((lead, own))
        # turns
        net = {k: np.zeros(3) for k in netpm}; L = 0.
        for j in range(len(a["segs"]) - 1):
            k0, k1 = a["segs"][j], a["segs"][j + 1]
            y1, ln = a["grow"][j + 1]; q = pull.get((k0, y1))
            if q is None: continue
            L += ln
            for k in ("trop", "light", "chance"):
                turn[k].append((np.linalg.norm(q[k]) * ln, ln)); net[k] += q[k].astype(float) * ln
            turn["all three"].append((np.linalg.norm(q["trop"] + q["light"] + q["chance"]) * ln, ln))
        # living wood bending: the angle between neighbours at birth against now
            h0, h1 = dict(head[k0]), dict(head[k1])
            if last in h0 and last in h1 and y1 in h1 and y1 in h0:
                bend = (h1[last] - h0[last]) - (h1[y1] - h0[y1])
                turn["weight and wood"].append((np.linalg.norm(bend), ln)); net["weight and wood"] += bend
        if L > 1:
            for k in net: netpm[k].append(np.linalg.norm(net[k]) / L)
    # the line the eye follows: the thickest way out, at the last year
    r = ys[last]; ks = r["k"].tolist(); idx = {k: i for i, k in enumerate(ks)}; kids = {}
    al = (r["flags"].astype(int) & 1) > 0
    far = np.zeros(len(r))
    for i in range(len(r) - 1, -1, -1):
        if not al[i]: continue
        far[i] += r["len"][i]
        q = idx.get(int(r["pk"][i]))
        if q is not None: kids.setdefault(q, []).append(i); far[q] = max(far[q], far[i])
    for b in big:
        i = idx[b]; way = 0.; hops = []
        total = far[i]
        while kids.get(i):
            j = max(kids[i], key=lambda c: far[c])
            way += r["len"][i]
            hi, hj = head[ks[i]][-1][1], head[ks[j]][-1][1]
            ang = np.degrees(np.arccos(np.clip(hi @ hj, -1, 1)))
            side = axis[ks[i]] != axis[ks[j]]
            turn["joint to a side shoot" if side else "joint on the axis"].append((np.radians(ang), r["len"][j]))
            if side: hops.append((way / total, ang))
            i = j
        takeover.append((len(hops), total, hops))
print("share of a limb's length grown when no side shoot can be born (its age plus the step is 1 or more): %.2f" % (barred / tot))
b = acc.pop("buds at full vigour")
for k, v in acc.items(): print("  %-32s %.2f a metre (full vigour %.2f)" % (k, v / tot, b / tot))
print("age of the leader when the limb was born, med %.2f; limb's own ageing, mean %.2f" % tuple([np.median([x[0] for x in parts]), np.mean([x[1] for x in parts])]))
print("turn, degrees a metre: every year's turn added up | what is left when turns cancel")
for k, v in turn.items():
    v = np.array(v)
    print("  %-22s n %4d  mean a joint %5.1f deg  a metre %5.1f%s" % (k, len(v), np.degrees(v[:, 0].mean()), np.degrees(v[:, 0].sum() / max(v[:, 1].sum(), 1e-9)), "  net %5.1f" % np.degrees(np.median(netpm[k])) if k in netpm else ""))
print("limbs whose longest way out leaves the axis for a side shoot: %d of %d, joints %s" % (sum(t[0] > 0 for t in takeover), len(takeover), [(round(x[0], 1), int(x[1])) for t in takeover for x in t[2]][:20]))
