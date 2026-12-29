"""Follow each axis of a traced tree. lives.py <prefix>..."""
import sys, numpy as np
F = "y birth order flags len bx by bz tx ty tz pa rec drive leaf lmid ltip ptip ctip gtip v cap sec gain debt lam h path".split()
D = np.dtype([("k", "<u8"), ("pk", "<u8")] + [(f, "<f4") for f in F])
Y = "y ltip ptip ctip gtip v cap got pa lam rec drive h".split()


def load(p):
    """Years of segments, axes by their first segment's key, axis of each segment."""
    a = np.fromfile(p + ".seg", D)
    ys = {int(y): a[a["y"] == y] for y in np.unique(a["y"])}
    axis, ax = {}, {}
    for y in sorted(ys):
        r = ys[y]
        fl = r["flags"].astype(int)
        al, term, old, main, cont = [(fl & b) > 0 for b in (1, 2, 4, 8, 16)]
        ks, pks = r["k"].tolist(), r["pk"].tolist()
        idx = {k: i for i, k in enumerate(ks)}
        nxt = {}
        for i in range(len(r)):
            k, pk = ks[i], pks[i]
            if k not in axis:
                ln = float(r["len"][i])
                if cont[i] and pk in axis:
                    A = ax[axis[pk]]
                    axis[k] = axis[pk]
                    A["segs"].append(k)
                    A["grow"].append((y, ln))
                    nxt[pk] = ln
                else:
                    axis[k] = k
                    ax[k] = dict(id=k, par=axis.get(pk), born=y, order=int(r["order"][i]), segs=[k], grow=[(y, ln)],
                                 z=float(r["bz"][i]), pa0=float(r["pa"][i]), rec=float(r["rec"][i]),
                                 light0=float(r["ltip"][i]), yr=[], end=None, why=None, stop=None, main=False)
            A = ax[axis[k]]
            if main[i]:
                A["main"] = True
            if k == A["id"] and not al[i] and A["end"] is None:
                q = idx.get(pk, -1)
                A["end"] = y
                A["shed"] = "own" if q < 0 or al[q] else "bearer"
        for A in ax.values():
            if A["end"] is not None or A["stop"] is not None:
                continue
            s = [k for k in A["segs"][-2:] if k in idx and old[idx[k]]]
            if not s or (A["segs"][-1] in idx and old[idx[A["segs"][-1]]] and s[-1] != A["segs"][-1]):
                continue
            i = idx[s[-1]]
            got = nxt.get(s[-1], 0.)
            q = r[i]
            A["yr"].append((y,) + tuple(float(q[f]) for f in "ltip ptip ctip gtip v cap".split()) + (got,) + tuple(float(q[f]) for f in "pa lam rec drive h".split()))
            if got == 0 and al[i] and not term[i]:
                A["stop"] = y
                A["why"] = "light" if q["ptip"] <= q["ctip"] else "short"
    return ys, ax, axis


T = lambda a: sum(g[1] for g in a["grow"])


def limbs_of(ax):
    return {k: a for k, a in ax.items() if not a["main"] and a["par"] is not None and ax[a["par"]]["main"]}


if __name__ == "__main__":
    for p in sys.argv[1:]:
        ys, ax, axis = load(p)
        last = max(ys)
        limbs = limbs_of(ax)
        big = {k for k, a in limbs.items() if a["end"] is None and T(a) >= 2}
        print(p.split("/")[-1], "axes", len(ax), "limbs born", len(limbs), "alive >=2 m", len(big), "orders", np.bincount([a["order"] for a in ax.values()]))
        print(" lambda at 10..100", np.round([ys[y]["lam"][0] for y in range(10, last + 1, 10)], 2))
        L = [a for a in ax.values() if a["par"] in limbs]
        for nm, S, m in (("on living long limbs", [a for a in L if a["par"] in big], sum(T(ax[b]) for b in big)), ("on all limbs", L, sum(map(T, limbs.values())))):
            d = {}
            for a in S:
                c = "stopped: " + a["why"] if a["why"] else "tip alive"
                c += ", shed " + a["shed"] if a["end"] else ", stands"
                d.setdefault(c, []).append(a)
            print(" ", nm, len(S), "born; a metre of limb", round(len(S) / m, 2))
            for c, v in sorted(d.items(), key=lambda x: -len(x[1])):
                print("   %-32s n %4d  length med %.2f max %.2f >=1m %3d  years med %d" % (
                    c, len(v), np.median([T(a) for a in v]), max(T(a) for a in v), sum(T(a) >= 1 for a in v), np.median([(a["end"] or a["stop"] or last) - a["born"] for a in v])))
