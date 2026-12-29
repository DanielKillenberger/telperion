"""One beech, two places: the same settings among close neighbours (closeness .968) and in the open (0), scored against forest and open scans together.
joint.py climb <minutes> <seed> <start.json> | table <name>=<rows.json>..."""
import glob, json, os, sys, time
from concurrent.futures import ProcessPoolExecutor
sys.path[:0] = ["/var/tmp/beech-climb/s"]
import beech as B, climb as C, yardstick as Y
import numpy as np
from search import Search
OUT, READ = "/var/tmp/beech-open/out/", "/var/tmp/beech-open/read/"; os.makedirs(OUT, exist_ok=True)
LONE = float(os.environ.get("LONE", 0)); SEEN = ("74_000164", "74_000045", "74_000138", "64_000016", "64_000186", "64_000196"); PLACES = {"forest": .968, "open": 0.}
W = {"bough": 1, "reach": 2, "lowest": float(os.environ.get('LOW', 1)), "sides": 1, "angles": float(os.environ.get('ANG', 2)), "thick": 3, "around": .5, "winding": .5, "limbs": 1, "forks": 1, "outline": 3, "full": 1.5}
FIGS = {n: B.COUNTS[n][1] for n in ("bough", "reach", "lowest", "sides", "angles", "around", "winding", "outline")} | {
    "thick": ("limb over trunk, low crown", "limb over trunk, middle crown"), "limbs": ("limbs a metre of crown",), "forks": ("thinner way over thicker",), "full": ("twigs in a crown's cube",)}
FULL = "twigs in a crown's cube"
import full
_celled = B.C.celled; _measured = B.C.measured; _last = [0.]
def _note(w): _last[0] = full.filled(w) * full.SEEN; return _celled(w)
def _with(tree, w):
    t = _measured(tree, w); t["figures"][FULL] = [_last[0]]; return t
B.C.celled, B.C.measured = _note, _with
def opened(ids):
    t = [C.sized(json.load(open(f))) for i in ids for f in glob.glob(f"{READ}*{i}.json")]
    for x in t:
        if not x["tree"]["breast"] > .1 and x["tree"]["breast"] == x["tree"]["breast"]: x["figures"]["limb over trunk, low crown"] = x["figures"]["limb over trunk, middle crown"] = []
        # Street trees lose their low limbs to the saw: the lowest limb is shown, not scored.
    return t
SCANS = {"forest": B.SCANS, "open": opened(SEEN)}
def scaled(ts):
    s = {}
    for fs in FIGS.values():
        for f in fs: v, w = Y.pooled(ts, f); s[f] = Y.spread(v, w) if len(v) > 2 else np.nan
    return s
import yardstick
HAS = "/var/tmp/beech-open/out/full.json"
if not os.path.exists(HAS):
    json.dump({"forest": [full.filled(yardstick.ply("/var/tmp/beech-scans/drought/trees/%s_float.ply" % n)) for n in yardstick.AGAINST], "open": [full.filled(yardstick.ply(glob.glob(f"/var/tmp/beech-open/ply/*{n}.ply")[0])) for n in SEEN]}, open(HAS, "w"))
for p, v in json.load(open(HAS)).items():
    for t, x in zip(SCANS[p], v): t["figures"][FULL] = [x]
SCALE = {p: scaled(t) for p, t in SCANS.items()}
def loss(trees, place, against=None):
    B.SCALE = SCALE[place]; ag = against or SCANS[place]
    use = {n: w for n, w in W.items() if not (place == "open" and n in (("lowest", "outline") if LONE else ("lowest",)))}
    told = {n: float(np.mean([B.far(trees, ag, f) for f in FIGS[n] if SCALE[place][f] == SCALE[place][f]])) for n in use}
    return sum(use[n] * v for n, v in told.items()) / sum(use.values()), told
def size(t, place):
    """Height at 100 years, and in the open a crown as wide as published for the trunk (Pretzsch and others 2015)."""
    h = t["tree"]["height"]; lo, hi = (30, 37) if place == "forest" else (17, 25); off = max(lo - h, h - hi, 0) / 3
    if place == "open":
        r = h * max(np.median(t["figures"][f]) if len(t["figures"][f]) else 0 for f in C.FAMILIES["crown"]); d = 100 * t["tree"]["breast"]
        if LONE: return off + max(LONE - r / h, 0) * 8 if r > 0 else off + 2  # the lone beech's crown is about as wide as it is tall
        off += max(abs(np.log(r / np.exp(.0111 + .471 * np.log(max(d, 5))))) - .12, 0) * 3 if d == d and r > 0 else 1
    return off
ROWS = {k: v for k, v in B.ROWS.items() if k != "neighbourCloseness"} | {"lateralAngleTarget": (-.6, 1.5), "lateralPitchHi": (-1, 1.5), "paAgingRate": (0, .025), "shootMaxM": (.4, 2), "shootOrthotropy": (0, .15), "apicalControl": (.05, .7)}
HELD = tuple(os.environ['HELD'].split(',')) if 'HELD' in os.environ else ('wanderRadPerM', 'wanderHi', 'sympodialAbort', 'sympodialOrderDecay', 'budStockPerM', 'budDecayRate', 'heightScale')
AGE = {'forest': 100, 'open': 70}
def climb(minutes, seed, start):
    free = {k: v for k, v in ROWS.items() if k not in HELD}; names = list(free); lo, hi = np.array(list(free.values())).T; first = B.preset() | {"insertionRad": .8, "shootOrthotropy": 0} | start
    x0 = np.clip((np.array([first.get(n, 0) for n in names]) - lo) / (hi - lo), 0, 1); search = Search(x0, float(os.environ.get('STEP', .12)), seed, 12)
    point = lambda x: {k: start[k] for k in HELD if k in start} | {n: round(float(v), 5) for n, v in zip(names, lo + (hi - lo) * x)}
    log = open(f"{OUT}climb-{seed}.jsonl", "a"); began = time.time()
    with ProcessPoolExecutor(int(os.environ.get("WORKERS", 2))) as pool:
        while time.time() - began < 60 * minutes:
            x = search.ask()
            if search.round == 0: x[0] = x0
            s = [int(k) for k in search.rng.integers(1000, 9999, 2)]; js = []
            for v in x:
                p = point(v)
                js += [(p | {"neighbourCloseness": .968}, k, 100, "wood") for k in s] + [(p | {"neighbourCloseness": 0.}, k, AGE["open"], "wood") for k in s] + [(p | {"neighbourCloseness": .968}, s[0], 40, "wood")]
            t = list(pool.map(B.grow, js)); l, parts = [], []
            for i in range(len(x)):
                g = t[5 * i:5 * i + 5]
                if any(a is None for a in g): l.append(6.); parts.append(None); continue
                f, o = loss(g[:2], "forest")[0], loss(g[2:4], "open")[0]
                sz = np.mean([size(a, "forest") for a in g[:2]]) + np.mean([size(a, "open") for a in g[2:4]])
                y = min(B.young(g[4:]), 4); parts.append([round(float(a), 2) for a in (f, o, sz, y)]); l.append(.5 * (f + o) + .25 * max(f, o) + .25 * sz + .1 * y)
            search.tell(x, l); b = int(np.argmin(l))
            log.write(json.dumps({"round": search.round, "loss": l, "parts": parts[b], "middle": point(np.clip(search.m, 0, 1)), "best": point(x[b])}) + "\n"); log.flush()
            print(f"{(time.time()-began)/60:5.1f} min {search.round} median {np.median(l):.3f} best {min(l):.3f} forest/open/size/young {parts[b]} step {search.step:.3f}", flush=True)
def table(sets, seeds=range(41, 47)):
    n = len(seeds); jobs = [(r | {"neighbourCloseness": c}, k, AGE[pl], "wood") for r in sets.values() for pl, c in PLACES.items() for k in seeds]
    with ProcessPoolExecutor(4) as pool: t = list(pool.map(B.grow, jobs))
    print(f"{'':22} score  size " + "".join(f"{k:>8}" for k in W) + " | height trunk limb/trunk low mid, limb low, widest, at trunk, outer")
    def row(name, ts, pl, ag=None):
        l, by = loss(ts, pl, ag); m = lambda f: np.median([np.median(x["figures"][f]) for x in ts if len(x["figures"].get(f, []))] or [np.nan])
        wide = np.median([max(np.median(x["figures"][f]) for f in C.FAMILIES["crown"] if len(x["figures"][f])) for x in ts])
        print(f"{name:14}{pl:8}{l:6.2f}{np.mean([size(x, pl) for x in ts]):6.2f} " + "".join(f"{by.get(k, np.nan):8.2f}" for k in W) + f" | {m('height'):.1f} {m('breast'):.2f} {m('limb over trunk, low crown'):.2f} {m('limb over trunk, middle crown'):.2f} {m('limb length, low crown'):.2f} {wide:.2f} {m('angle at the trunk'):.0f} {m('angle, last third'):.0f}")
    for pl in PLACES:
        S = SCANS[pl]; r = [loss([s], pl, [o for o in S if o is not s])[0] for s in S]; print(f"a real tree   {pl:8}{np.median(r):6.2f}"); row("all scans", S, pl)
    for i, name in enumerate(sets):
        for j, pl in enumerate(PLACES):
            g = [a for a in t[2 * n * i + n * j:2 * n * i + n * (j + 1)] if a]; row(name, g, pl)
if __name__ == "__main__":
    what, *r = sys.argv[1:]; load = lambda f: (lambda d: d.get("traits", {}).get("form", d))(json.load(open(f)))
    if what == "climb": climb(float(r[0]), int(r[1]), load(r[2]))
    else: table({n: load(f) for n, f in (a.split("=") for a in r)})
