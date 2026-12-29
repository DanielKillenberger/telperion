"""The one last reading: today's beech and the new rows, nine seeds nothing was chosen by, read as points,
beside the compared scans and the nine fresh ones. final.py <new.json> [grow|fresh|table]"""
import json, os, sys
from concurrent.futures import ProcessPoolExecutor
sys.path.insert(0, "/var/tmp/beech-climb/s")
import climb_beech as B
import climb as C
import numpy as np
import yardstick as Y
from trace import Traced
D, F, N = "/var/tmp/beech-climb/final/", "/var/tmp/beech-scans/fresh/", ("2214_09", "2214_14", "2215_19", "2215_23", "2218_06", "2218_26", "2219_06", "2220_02", "2221_21")
SEEDS = tuple(range(41, 50))
TEN = ["lowest limb", "side branches a metre of limb", "angle at the trunk", "angle, middle third", "angle, last third",
       "limb over trunk, low crown", "gap around the trunk over even", "limb length, low crown", "limb length, middle crown", "winding"]


def one(job):
    name, rows, seed = job
    out = f"{D}{name}-{seed}.json"
    if os.path.exists(out): return
    if name == "fresh":
        p = Y.ply(f"{F}{seed}_float.ply"); p -= [*np.median(p[:, :2], 0), p[:, 2].min()]
        t = C.measured(Traced(p), p)
    else:
        t = B.grow((rows, seed, 100, "points"))
    json.dump(t, open(out, "w"), default=float)


def held(name, ids): return [C.sized(json.load(open(f"{D}{name}-{i}.json"))) for i in ids if os.path.exists(f"{D}{name}-{i}.json")]


if __name__ == "__main__":
    os.makedirs(D, exist_ok=True)
    what = sys.argv[2]
    if what != "table":
        rows = json.load(open(sys.argv[1]))
        jobs = [("fresh", None, n) for n in N] if what == "fresh" else [(n, r, s) for s in SEEDS for n, r in (("new", rows), ("today", {}))]
        with ProcessPoolExecutor(int(os.environ.get("WORKERS", 4))) as pool: list(pool.map(one, jobs))
    else:
        sets = {"compared": B.SCANS, "fresh": held("fresh", N), "today": held("today", SEEDS), "new": held("new", SEEDS)}
        show = list(dict.fromkeys(TEN + [f for _, fs in B.COUNTS.values() for f in fs]))
        for f in show:
            v = {n: Y.quantiles(*Y.pooled(t, f), (.1, .5, .9)) if len(Y.pooled(t, f)[0]) else [np.nan] * 3 for n, t in sets.items()}
            print(f"{f:32}" + "".join(f"  {n} " + "/".join(f"{x:.2f}" for x in q) for n, q in v.items()))
        # Both bars, against either half; a real tree is judged beside the rest of its own half.
        ten = lambda ts, ag: np.nanmean([Y.middle([Y.gap([t], ag, f, B.SCALE[f]) for t in ts]) for f in TEN])
        for half in ("compared", "fresh"):
            ag = sets[half]
            real = [B.loss([t], [o for o in ag if o is not t])[0] for t in ag]
            r10 = np.nanmean([Y.middle([Y.gap([t], [o for o in ag if o is not t], f, B.SCALE[f]) for t in ag]) for f in TEN])
            print(f"\nagainst the {half} scans: real tree {np.median(real):.2f} (each {np.round(sorted(real), 2)}), ten figures {r10:.2f}")
            for n in ("today", "new"):
                l, by = B.loss(sets[n], ag); each = [B.loss([t], ag)[0] for t in sets[n]]
                print(f"  {n:6} set {l:.2f}, middle tree {np.median(each):.2f}, ten figures {ten(sets[n], ag):.2f} | " + " ".join(f"{k} {v:.2f}" for k, v in by.items()))
