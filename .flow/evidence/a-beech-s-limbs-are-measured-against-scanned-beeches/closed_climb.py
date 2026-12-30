"""The forest beech climbs again with the crown's leaf in its score. EXAMPLES names the folder of a built leaf_place.rs;
climb.py and search.py are those of trees-climb-towards-scans, beside climb_beech.py (as beech.py).
closed_climb.py climb <minutes> <seed> <three|eight> <start.json> | table <seeds,> <name>=<rows.json>..."""
import json, os, subprocess, sys, tempfile, time
from concurrent.futures import ProcessPoolExecutor
import climb_beech as B, climb as C
import numpy as np
from search import Search
from trace import Grown
from thin_kit import crown
E, OUT = os.environ["EXAMPLES"] + "/leaf_place", os.environ.get("OUT", "/tmp")
SIDE = os.environ.get("SIDE_ROW")
FOREST, LONE = {"neighbourCloseness": .968, "neighbourHeight": .6}, {"neighbourCloseness": 0., "neighbourHeight": .6}
HELD_BACK = tuple(range(71, 80))           # never grown in a climb
FREE = {"branchReadiness": (1, 14), "apicalControl": (.05, .95), "paStepBranch": (.08, .8)}
MORE = {"shootMaxM": (.3, 1.6), "paAgingRate": (0, .02), "heightScale": (40, 200), "lateralAngleTarget": (0, 1.3), "crownArrest": (0, .9)}
if SIDE: FREE |= {k: (.15, 1.6) for k in SIDE.split(",")}
TALL = float(os.environ.get("TALL", 1))
# low end, high end, and how far outside counts one
WANT = {"tall": (30, 36, 2), "trunk": (.44, .72, .08), "first": (.33, .5, .08), "over": (4.2, 5.6, .7), "dense": (.76, 1.05, .12), "top": (1.0, 2.4, .3)}


def grow(job, scans=True):
    rows, seed, age = job; rows = dict(rows); env = os.environ | {"SIDE": str(rows.pop("_later", 1)), "BORN": str(rows.pop("_born", 1))} | {k: str(rows.pop("_" + k, 0)) for k in ("POW", "HEAVY", "DIE")}
    with tempfile.TemporaryDirectory(dir=OUT) as d:
        json.dump({"traits": {"form": rows}}, open(d + "/r.json", "w"))
        try: o = subprocess.run([E, d + "/r.json", str(seed), str(age), d + "/l", "european-beech", d + "/w.f32"], capture_output=True, text=True, timeout=90, env=env)
        except subprocess.TimeoutExpired: return None
        if o.returncode: return None
        L = np.fromfile(d + "/l", "<f4").reshape(-1, 4).astype(float); area = float(o.stdout.split()[1]) if o.stdout.startswith("drawn") else float(o.stdout.splitlines()[-1].split()[1])
        try: c = crown(L, area); t = C.measured(*(lambda g: (g, C.celled(g.wood())))(Grown(d + "/w.f32")))
        except (ValueError, IndexError): return None
    f = lambda n: float(np.median(t["figures"][n])) if len(t["figures"].get(n, [])) else np.nan
    return dict(tall=t["tree"]["height"], trunk=t["tree"]["breast"], first=f("lowest limb"), over=c["tlai"], dense=c["dens"], top=c["topd"], leaf=area, wide=2 * np.sqrt(c["ground"] / np.pi),
                limb=f("limb length, low crown") * t["tree"]["height"], sides=f("side branches a metre of limb"), a=f("angle at the trunk"), z=f("angle, last third"), told=t)


def off(v, k):
    lo, hi, by = WANT[k]
    return min(max(lo - v, v - hi, 0) / by, 4) if v == v else 4


def loss(old, forty, lone):
    if any(t is None for t in old + forty + lone): return 9., None
    m = {k: np.mean([off(t[k], k) for t in old]) for k in WANT}
    shape = B.loss([t["told"] for t in old])[0]
    y = max(13 - forty[0]["tall"], forty[0]["tall"] - 20, 0) / 2 + max(9 - lone[0]["tall"], 0) / 1.5
    m["tall"] *= TALL; m["dense"] *= float(os.environ.get("DENSE", 1)); m["first"] *= float(os.environ.get("DENSE", 1))
    return float(np.mean(list(m.values())) + .5 * shape + .25 * min(y, 4)), [round(float(v), 2) for v in (*m.values(), shape, y)]


def climb(minutes, seed, which, start):
    free = FREE | (MORE if which == "eight" else {}); names = list(free); lo, hi = np.array(list(free.values())).T
    base = json.load(open(start)); x0 = np.clip((np.array([base.get(n, .5) for n in names]) - lo) / (hi - lo), 0, 1)
    s = Search(x0, .15, seed, 12); point = lambda x: base | {n: round(float(v), 5) for n, v in zip(names, lo + (hi - lo) * x)}
    log = open(f"{OUT}/climb-{os.environ.get('TAG', '')}{which}-{seed}.jsonl", "a"); began = time.time()
    with ProcessPoolExecutor(int(os.environ.get("WORKERS", 4))) as pool:
        while time.time() - began < 60 * minutes and not os.path.exists("/tmp/look/quiet"):
            x = s.ask()
            if s.round == 0: x[0] = x0
            k = [int(v) for v in s.rng.integers(1000, 9999, 2)]; js = []
            for v in x: p = point(v); js += [(p | FOREST, k[0], 100), (p | FOREST, k[1], 100), (p | FOREST, k[0], 40), (p | LONE, k[0], 40)]
            t = list(pool.map(grow, js)); r = [loss(t[4 * i:4 * i + 2], t[4 * i + 2:4 * i + 3], t[4 * i + 3:4 * i + 4]) for i in range(len(x))]
            l = [a for a, _ in r]; s.tell(x, l); b = int(np.argmin(l))
            log.write(json.dumps({"round": s.round, "loss": l, "parts": r[b][1], "middle": point(np.clip(s.m, 0, 1)), "best": point(x[b])}) + "\n"); log.flush()
            print(f"{(time.time()-began)/60:4.1f} {s.round} mid {np.median(l):.2f} best {min(l):.2f} {r[b][1]} " + " ".join(f"{n[:9]}={v:.3g}" for n, v in zip(names, lo + (hi - lo) * np.clip(s.m, 0, 1))), flush=True)


PL = (("forest", FOREST, 100),) if os.environ.get("ONLY") else ((("forest", FOREST, 100), ("lone", LONE, 100)) if os.environ.get("TWO") else None)
COLS = ("tall", "trunk", "first", "over", "dense", "top", "leaf", "wide", "limb", "sides", "a", "z")
def table(seeds, sets, places=PL or (("forest", FOREST, 100), ("forest", FOREST, 40), ("lone", LONE, 40), ("lone", LONE, 100))):
    jobs = [(r | p, k, a) for r in sets.values() for _, p, a in places for k in (seeds if not (p is LONE and a == 100) else seeds[:3])]
    with ProcessPoolExecutor(int(os.environ.get("WORKERS", 6))) as pool: t = iter(list(pool.map(grow, jobs)))
    print(f"{'':28}" + "".join(f"{c:>8}" for c in COLS) + "   shape")
    for n in sets:
        for pn, p, a in places:
            k = len(seeds if not (p is LONE and a == 100) else seeds[:3]); g = [x for x in (next(t) for _ in range(k)) if x]
            if not g: print(n, pn, a, "none grew"); continue
            print(f"{n:16}{pn:7}{a:4} " + "".join(f"{np.nanmedian([x[c] for x in g]):8.2f}" for c in COLS) + (f"{B.loss([x['told'] for x in g])[0]:8.2f}" if pn == "forest" and a == 100 else "") + ("" if len(g) == k else f" {k-len(g)} failed"))


if __name__ == "__main__":
    w, *r = sys.argv[1:]
    if w == "climb": climb(float(r[0]), int(r[1]), r[2], r[3])
    else: table([int(x) for x in r[0].split(",")], {n: json.load(open(f)) for n, f in (a.split("=") for a in r[1:])})
