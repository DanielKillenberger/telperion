"""Shade levels a shoot: arms beside each other. shade_try.py <case,...> <k:turn,...> <seeds>   env LAST=1: shoots against wood above"""
import json, os, subprocess, sys
import numpy as np
from concurrent.futures import ProcessPoolExecutor
S = os.environ["OTHERS"]  # .flow/evidence/trees-climb-towards-scans
sys.path[:0] = [S]
import shade as H, climb as C
G, W = "/var/tmp/beech-light/target/ci/examples/beech_wood", "/var/tmp/beech-light-run"
R = os.environ["REPO"]; E = R + "/.flow/evidence/a-beech-s-limbs-are-measured-against-scanned-beeches"
load = lambda f: (lambda d: d.get("traits", {}).get("form", d.get("rows", d)))(json.load(open(f)))
P = f"{S}/plane.rows.json"
CASES = {"today-forest": ({"neighbourCloseness": .968}, 100), "today-open": ({"neighbourCloseness": 0}, 100),
         "dome-forest": (load(E + "/dome-beech.json") | {"neighbourCloseness": .968}, 100), "dome-open": (load(E + "/dome-beech.json") | {"neighbourCloseness": 0}, 100), "plane": (None, 60)}
def one(j):
    case, arm, s = j; rows, age = CASES[case]; k, t = arm.split(":"); st = f"{W}/{case}-{k}-{t}"; pre = "european-beech"; d = {"traits": {"form": rows}}
    if case == "plane":
        d = json.load(open("/var/tmp/climb/plane-start.json")); d["traits"]["form"] |= {"neighbourCloseness": 0} | load(P); pre = "ordinary"
    json.dump(d, open(f"{st}-{s}.json", "w"))
    g = subprocess.run([G, pre, f"{st}-{s}.json", str(s), str(age), "--out", st], capture_output=True, text=True, env=os.environ | {"TRY_SHADE": k, "TRY_TURN": t})
    assert not g.returncode, g.stderr
    f = f"{st}-{s}-{age}.f32"; tree = C.Grown(f); os.remove(f); at, top = tree.at, tree.at[:, 2].max()
    i = np.flatnonzero((tree.parent >= 0) & (tree.r1 < .004)); run = at[i] - at[tree.parent[i]]; n = np.linalg.norm(run, axis=1); lev = np.abs(np.degrees(np.arcsin(np.clip(run[:, 2] / np.maximum(n, 1e-9), -1, 1)))); z = at[i, 2] / top
    flat = [np.average(lev[q] < 20, weights=n[q]) for q in (z < .5, (z >= .5) & (z < .8), z >= .8)]
    c = at - np.median(at, 0) * [1, 1, 0]; wide = 2 * np.quantile(np.hypot(c[:, 0], c[:, 1]), .99)
    a = H.shoots(tree, s) if os.environ.get("LAST") else np.zeros((0, 8)); m = lambda lo, hi: np.median(a[(a[:, 1] >= lo) & (a[:, 1] < hi), 7]) if len(a) else np.nan
    b = H.beside(a[a[:, 1] >= .2])[0] if len(a) else np.nan
    if len(a): q = a[(a[:, 1] > .5) & (a[:, 1] < .8)]; o = np.array_split(q[np.argsort(q[:, 2]), 7], 3); third = [np.median(o[0]), np.median(o[2])] if len(q) > 9 else [np.nan] * 2
    else: third = [np.nan] * 2
    return case, arm, [top, wide, *(100 * np.array(flat)), m(.2, .6), m(.6, 1.1), b, *third, len(a), n[tree.parent[i] >= 0].sum() / 1000]
if __name__ == "__main__":
    cases, arms, seeds = (a.split(",") for a in sys.argv[1:])
    with ProcessPoolExecutor(int(os.environ.get("WORKERS", 4))) as p: got = list(p.map(one, [(c, a, int(s)) for c in cases for a in arms for s in seeds]))
    print(f"{'':14}{'arm':>7}  tall  wide | twigs within 20 deg of level %: low mid top | shoots low high | per spread of wood above | least, most shaded third | shoots | twig km")
    for c in cases:
        for a in arms:
            v = np.nanmean([x for k, b, x in got if (k, b) == (c, a)], 0); print(f"{c:14}{a:>7} {v[0]:5.1f} {v[1]:5.1f} | {v[2]:4.0f} {v[3]:4.0f} {v[4]:4.0f} | {v[5]:4.0f} {v[6]:4.0f} | {v[7]:5.1f} | {v[8]:4.0f} {v[9]:4.0f} | {v[10]:6.0f} | {v[11]:.1f}")
