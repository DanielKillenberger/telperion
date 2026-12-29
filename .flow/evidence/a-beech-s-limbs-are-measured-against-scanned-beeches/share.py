"""Which rows give a limb its share of the leaf: groups of the grown plane's rows put into the beech, and single rows moved.
share.py <base.json> <out folder> <age> <seeds> <what: groups | rows.json...>"""
import json, os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
import numpy as np
import own_wood as O
W = json.load(open("plane-grown.json"))["traits"]
def pick(g, *ks): return {g: {k: W[g][k] for k in ks}}
GROUPS = {
    "as it is": {},
    "fine shoots": pick("form", "caulineFrac", "fineShootLeafM2", "fineShootLenM", "rosetteLeafCap", "twigReachM", "twigForkProb", "twigRadialScale", "secondaryGrowth"),
    "light and leaf": pick("wood", "extinctionK", "leafDarkRespRate", "pMax", "lmaC", "leafWetKgM2"),
    "sapwood": pick("wood", "leafPerSapwoodHi", "leafPerSapwoodLo", "sapwoodRingsHi", "sapwoodRingsLo"),
    "angles": pick("form", "insertionPaSlope", "insertionRad", "lateralAngleTarget", "lateralPitchHi", "tropism", "tropismHi", "boughUpturn", "upturnHalfM", "twigDroopHi", "twigDroopLo", "lateralPlanarity"),
    "ageing": pick("form", "paAgingRate", "paStepBranch", "sympodialOrderDecay", "sympodialAbort"),
    "lead": pick("form", "apicalControl", "apicalRelax", "apicalRelaxHeightM", "crownArrest"),
    "budding": pick("form", "acrotonyStart", "basitony", "branchReadiness", "budDecayRate", "budStockPerM"),
    "size": pick("form", "shootMaxM", "heightScale"),
    "wander": pick("form", "wanderHi", "wanderRadPerM"),
    "all form": {"form": W["form"]}, "all wood": {"wood": W["wood"]}, "all of both": {"form": W["form"], "wood": W["wood"]},
}
def read(r, w):
    alive, par, leaf, metres, *_ = O.carry(r, w); main = ((r["flags"].astype(int) & 8) > 0) & alive
    par = np.array(par); i = np.flatnonzero(alive & ~main & (par >= 0)); i = i[main[par[i]]]; top = r["tz"][alive].max()
    s, S = r["sec"][i], r["sec"][par[i]]; thick = 2 * np.sqrt(s / np.pi)
    kin = np.where(alive & (par >= 0), par, 0); sh = leaf[i] / np.maximum(leaf[par[i]], 1e-9)
    big = (thick >= .05) & (r["bz"][i] < .6 * top)
    fc = r["flags"].astype(int) & 1; t = np.flatnonzero(main & (r["bz"] <= 1.3) & (r["tz"] > 1.3))[0]
    return top, 200 * np.sqrt(r["sec"][t] / np.pi), leaf[main].max(), big.sum(), sh[big].mean() if big.any() else 0, np.sort(sh[big])[-3:].mean() if big.sum() > 2 else 0, np.median(np.sqrt(s / S)[big]) if big.any() else 0, np.sort(np.sqrt(s / S)[big])[-3:].mean() if big.sum() > 2 else 0, np.median(metres[i][big]) if big.any() else 0
def one(job):
    name, base, extra, seed, age, out = job
    rows = {"traits": {g: base["traits"].get(g, {}) | extra.get(g, {}) for g in {*base["traits"], *extra}}}
    p = f"{out}/{name.replace(' ', '-')}-{seed}"; json.dump(rows, open(p + ".json", "w"))
    for s in (".seg", ".pull"):
        if os.path.exists(p + s): os.remove(p + s)
    d = subprocess.run([O.B, "european-beech", p + ".json", str(seed), str(age), "--heights"], env=os.environ | {"TRY_TRACE": p}, capture_output=True, text=True, timeout=90)
    if d.returncode: return name, d.stderr[-200:]
    r = O.last(p); w = O.wood("", "european-beech", "") | rows["traits"].get("wood", {})
    for s in (".seg", ".pull"):
        if os.path.exists(p + s): os.remove(p + s)
    return name, read(r, w)
if __name__ == "__main__":
    base, out, age, seeds, *what = sys.argv[1:]; os.makedirs(out, exist_ok=True); base = json.load(open(base))
    sets = GROUPS if what == ["groups"] else {os.path.basename(f)[:-5]: json.load(open(f))["traits"] for f in what} | {"as it is": {}}
    jobs = [(n, base, x, s, age, out) for n, x in sets.items() for s in seeds.split(",")]
    with ThreadPoolExecutor(int(os.environ.get("WORKERS", 3))) as pool: got = list(pool.map(one, jobs))
    print(f"{'limbs of 5 cm and more, below .6 height':40} height trunk leaf  n | share mean top3 | over trunk mid top3 | metres")
    for n in sets:
        g = [x for m, x in got if m == n]; bad = [x for x in g if isinstance(x, str)]
        if bad: print(f"{n:40}", bad[0]); continue
        m = np.mean(g, 0); print(f"{n:40} {m[0]:5.1f} {m[1]:5.0f} {m[2]:5.0f} {m[3]:3.0f} | {m[4]:.3f} {m[5]:.3f} | {m[6]:.2f} {m[7]:.2f} | {m[8]:.0f}")
