"""The one last reading: nine new seeds against nine fresh forest scans and three unseen open ones. lastly.py <name>=<rows.json>..."""
import glob, json, os, sys
from concurrent.futures import ProcessPoolExecutor
import joint as J
J_READ = J.READ; J.READ = "/var/tmp/beech-open/unseen/"
import full, yardstick as Y, numpy as np
A = {"forest": [J.C.sized(json.load(open(f))) for f in sorted(glob.glob("/var/tmp/beech-climb/final/fresh-*.json"))], "open": J.opened(("74_000068", "20_000023", "74_000036"))}
clouds = {"forest": [f"/var/tmp/beech-scans/fresh/{os.path.basename(f)[6:-5]}_float.ply" for f in sorted(glob.glob("/var/tmp/beech-climb/final/fresh-*.json"))], "open": sorted((glob.glob(f"/var/tmp/beech-open/ply/*{i}.ply")[0] for i in ("74_000068", "20_000023", "74_000036")), key=lambda p: ("74_000068", "20_000023", "74_000036").index(p[-13:-4]))}
J.READ = J_READ; assert len(A["open"]) == 3 and len(A["forest"]) == 9
def grown(job):
    """A tree as B.grow reads it; with HOW=points from a cloud of points drawn on its wood, as the scans are, its fullness from the same points."""
    rows, seed, age = job
    if os.environ.get("HOW") != "points": return J.B.grow((rows, seed, age, "wood"))
    keep = []; old = J.B.Traced; J.B.Traced = lambda p: (keep.append(full.filled(p)), old(p))[1]
    try: t = J.B.grow((rows, seed, age, "points"))
    finally: J.B.Traced = old
    if t: t["figures"][J.FULL] = keep
    return t
if __name__ == "__main__":
    PL = os.environ.get("PL", "forest,open").split(","); A = {k: A[k] for k in PL}; J.PLACES = {k: J.PLACES[k] for k in PL}
    load = lambda f: (lambda d: d.get("traits", {}).get("form", d))(json.load(open(f)))
    sets = {n: load(f) for n, f in (a.split("=") for a in sys.argv[1:])}; S = range(51, 60)
    with ProcessPoolExecutor(int(os.environ.get("WORKERS", 4))) as p:
        for pl in A:
            for t, v in zip(A[pl], p.map(full.one, clouds[pl])): t["figures"][J.FULL] = [v]
        got = list(p.map(grown, [(r | {"neighbourCloseness": c}, s, J.AGE[pl]) for r in sets.values() for pl, c in J.PLACES.items() for s in S]))
    m = lambda ts, f: np.median([np.median(x["figures"][f]) for x in ts if len(x["figures"].get(f, []))] or [np.nan])
    F = ["height", "breast", "limb over trunk, low crown", "limb over trunk, middle crown", "limb length, low crown", "lowest limb", "limbs a metre of crown", "side branches a metre of limb", "angle at the trunk", "angle, middle third", "angle, last third", "reach of a lone bough", J.FULL]
    print("columns:", [f[:14] + f[-12:] if len(f) > 26 else f for f in F])
    for pl in A:
        pool = J.SCANS[pl] if pl == "open" else A[pl]
        real = [J.loss([t], pl, [o for o in pool if o is not t])[0] for t in A[pl]]
        print(f"-- {pl}: each unseen real tree against the other scans {np.round(np.sort(real), 2)} |", " ".join(f"{m(A[pl], f):.2f}" for f in F))
        for i, n in enumerate(sets):
            k = 9 * (len(PL) * i + PL.index(pl)); g = [x for x in got[k:k + 9] if x]; l, by = J.loss(g, pl, A[pl]); each = [J.loss([x], pl, pool)[0] for x in g]
            print(f"   {n:8} set {l:.2f}, one tree {np.median(each):.2f} |", " ".join(f"{m(g, f):.2f}" for f in F), "|", " ".join(f"{a} {b:.1f}" for a, b in by.items()))
