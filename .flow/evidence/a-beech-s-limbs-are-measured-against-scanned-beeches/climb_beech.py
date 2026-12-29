"""The beech's climb towards the nine compared scans, with another session's
search (climb.py and search.py of trees-climb-towards-scans, beside this file). beech.py climb <minutes> <seed> [since.json] | table <name>=<rows.json>... | time <rows.json>"""
import json, os, resource, subprocess, sys, time
from concurrent.futures import ProcessPoolExecutor
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import climb as C
import numpy as np
import yardstick as Y
from search import Search
from trace import Grown, Traced
R, OUT, WORK, GROW = "/var/tmp/beech-scripts/read3", "/var/tmp/beech-climb/out", "/var/tmp/beech-climb/work", "/var/tmp/beech-climb/beech_wood"
for d in (OUT, WORK): os.makedirs(d, exist_ok=True)
WORKERS = int(os.environ.get("WORKERS", 4))
# What counts, and how much: the ten figures, the lone bough and limb reach double.
COUNTS = {
    "bough": (2, ("reach of a lone bough",)),
    "reach": (2, ("limb length, low crown", "limb length, middle crown")),
    "lowest": (1, ("lowest limb",)), "sides": (1, ("side branches a metre of limb",)),
    "angles": (1, ("angle at the trunk", "angle, middle third", "angle, last third")),
    "thick": (1, ("limb over trunk, low crown",)), "around": (1, ("gap around the trunk over even",)),
    "winding": (1, ("winding",)), "size": (1, ("height", "breast")),
    "rest": (1, ("limbs a metre of crown", "limb length, high crown", "turning deg/m", *C.FAMILIES["trunk"])),
    "outline": (1.5, C.FAMILIES["crown"]),
}
ROWS = {
    "heightScale": (30, 200), "shootMaxM": (0.4, 1.4), "apicalControl": (0.05, 0.6), "apicalRelax": (0, 1),
    "apicalRelaxHeightM": (4, 30), "branchReadiness": (0.8, 6), "paStepBranch": (0.08, 0.4), "paAgingRate": (0.003, 0.025),
    "insertionRad": (0.35, 1.3), "insertionPaSlope": (-0.4, 0.8), "lateralAngleTarget": (0, 1.5), "lateralPitchHi": (-0.4, 1.5),
    "tropism": (0.1, 2.0), "tropismHi": (0, 2.0), "phototropism": (0, 0.45), "wanderRadPerM": (0.05, 0.8), "wanderHi": (0.2, 2),
    "sympodialAbort": (0, 0.5), "acrotonyStart": (0, 0.9), "lateralPlanarity": (0, 0.7), "crownArrest": (0, 0.8), "sympodialOrderDecay": (0, 1), "basitony": (0, 0.4), "boughUpturn": (-0.6, 0.9),
    "budDecayRate": (0.02, 0.25), "budStockPerM": (3, 150), "neighbourCloseness": (0.5, 1),
}
START = {"paStepBranch": .228, "paAgingRate": .0075, "branchReadiness": 1.5803, "lateralPitchHi": 1.15, "lateralAngleTarget": .4896,
         "tropismHi": .3937, "tropism": .482, "insertionPaSlope": -.1167, "wanderRadPerM": .25, "wanderHi": .95, "sympodialAbort": .02,
         "apicalControl": .05, "neighbourCloseness": 1, "shootMaxM": .8322, "crownArrest": 0, "heightScale": 50}

def preset():
    text = open("crates/telperion-core/presets/european-beech.values")
    return {l.split("/")[3].split(" ")[0]: float(l.split("=")[1]) for l in text if l.startswith("/traits/form/")}

def grow(job):
    rows, seed, age, how = job
    stem = f"{WORK}/{os.getpid()}"
    with open(stem + ".json", "w") as f: json.dump({"traits": {"form": rows}}, f)
    try:
        done = subprocess.run([GROW, "european-beech", stem + ".json", str(seed), str(age), "--out", stem], capture_output=True, text=True, timeout=60,
                              preexec_fn=lambda: resource.setrlimit(resource.RLIMIT_AS, (1_500_000_000,) * 2))
        if done.returncode: return None
        path = f"{stem}-{seed}-{age}.f32"; tree = Grown(path); os.remove(path)
        if how == "points":
            p = tree.points(seed); p -= [0, 0, p[:, 2].min()]
            return C.measured(Traced(p), p)
        return C.measured(tree, C.celled(tree.wood()))
    except (subprocess.TimeoutExpired, ValueError, IndexError): return None

SCANS = [C.sized(t) for t in Y.held(R, "scan", Y.AGAINST)]
SCALE = {}
for f in SCANS[0]["figures"]:
    v, w = Y.pooled(SCANS, f); SCALE[f] = Y.spread(v, w) if len(v) > 2 else np.nan

def far(trees, against, f):
    cap = lambda g: min(g, 4.0) if g == g else 4.0
    return (cap(Y.gap(trees, against, f, SCALE[f])) + float(np.median([cap(Y.gap([t], against, f, SCALE[f])) for t in trees]))) / 2

def loss(trees, against=None):
    against = against or SCANS
    told = {n: float(np.mean([far(trees, against, f) for f in fs if SCALE[f] == SCALE[f]])) for n, (_, fs) in COUNTS.items()}
    return sum(COUNTS[n][0] * v for n, v in told.items()) / sum(w for w, _ in COUNTS.values()), told

def young(trees):
    """At the shipped age: no limb near the ground, a beech of its age's height, no lone bough."""
    over = lambda v, lo, hi, by: max(lo - v, v - hi, 0) / by
    each = [over(t["figures"]["lowest limb"][0], .25, .6, .1) + over(t["tree"]["height"], 14, 20, 3) + over(t["tree"]["jut"], 0, .6, .2) for t in trees]
    return float(np.mean(each))

def score(old, forty):
    if any(t is None for t in old + forty): return 4.0
    tall = np.mean([max(30 - t["tree"]["height"], t["tree"]["height"] - 37, 0) / 3 for t in old])
    return loss(old)[0] + 0.3 * min(young(forty), 4) + 0.3 * tall

def climb(minutes, seed, since=None):
    names = list(ROWS); lo, hi = np.array(list(ROWS.values())).T
    first = preset() | START | (since or {})
    first.setdefault("insertionRad", .8); [first.setdefault(k, 0) for k in ("acrotonyStart", "basitony", "boughUpturn")]
    x0 = np.clip((np.array([first[n] for n in names]) - lo) / (hi - lo), 0, 1)
    search = Search(x0, float(os.environ.get("STEP", .1)) if since else .18, seed, 12)
    point = lambda x: {n: round(float(v), 5) for n, v in zip(names, lo + (hi - lo) * x)}
    log = open(f"{OUT}/climb-{seed}.jsonl", "w"); began = time.time()
    with ProcessPoolExecutor(WORKERS) as pool:
        while time.time() - began < 60 * minutes:
            x = search.ask()
            if search.round == 0: x[0] = x0
            s = [int(k) for k in search.rng.integers(1000, 9999, 4)]
            js = [(point(v), k, a, "wood") for v in x for k, a in ((s[0], 100), (s[1], 100), (s[2], 100), (s[3], 100), (s[0], 40), (s[1], 40))]
            t = list(pool.map(grow, js))
            l = [score(t[6 * k : 6 * k + 4], t[6 * k + 4 : 6 * k + 6]) for k in range(len(x))]
            search.tell(x, l)
            log.write(json.dumps({"round": search.round, "loss": l, "middle": point(np.clip(search.m, 0, 1)), "best": point(x[int(np.argmin(l))])}) + "\n"); log.flush()
            print(f"{(time.time()-began)/60:5.1f} min round {search.round} median {np.median(l):.3f} best {min(l):.3f} step {search.step:.3f}", flush=True)

def show(sets, how="wood", seeds=tuple(range(11, 20))):
    with ProcessPoolExecutor(WORKERS) as pool:
        t = list(pool.map(grow, [(r, k, a, how if a == 100 else "wood") for r in sets.values() for a in (100, 40) for k in seeds]))
    n = len(seeds); told = {}
    fs = [f for _, g in list(COUNTS.values())[:-2] for f in g]
    print(" " * 14 + " score young " + "".join(f"{k:>8}" for k in COUNTS) + " | medians: " + " / ".join(fs))
    med = lambda ts: " ".join(f"{Y.quantiles(*Y.pooled(ts, f), .5):.2f}" for f in fs)
    real = [loss([s], [o for o in SCANS if o is not s]) for s in SCANS]
    print(f"{'a real tree':14}{np.median([r[0] for r in real]):6.2f}      " + "".join(f"{np.median([r[1][k] for r in real]):8.2f}" for k in COUNTS), "|", med(SCANS))
    for i, name in enumerate(sets):
        old = [x for x in t[2 * n * i : 2 * n * i + n] if x]; forty = [x for x in t[2 * n * i + n : 2 * n * (i + 1)] if x]
        l, by = loss(old); told[name] = l
        print(f"{name:14}{l:6.2f}{young(forty):6.2f}" + "".join(f"{by[k]:8.2f}" for k in COUNTS), "|", med(old))
        print(f"{'':14}each {np.round([loss([x])[0] for x in old], 2)}; at 40: height {np.median([x['tree']['height'] for x in forty]):.1f} trunk {np.median([x['tree']['breast'] for x in forty]):.2f} lowest limb {np.round(sorted(x['figures']['lowest limb'][0] for x in forty), 2)} bough {np.median([x['tree']['jut'] for x in forty]):.2f}", len(old), len(forty))
    return told

if __name__ == "__main__":
    what, *rest = sys.argv[1:]
    load = lambda f: json.load(open(f))
    if what == "climb": climb(float(rest[0]), int(rest[1]), load(rest[2]) if len(rest) > 2 else None)
    else:
        how = "points" if what == "points" else "wood"
        sets = {n: (START if f == "start" else {} if f == "today" else load(f)) for n, f in (r.split("=") for r in rest)}
        show(sets, how)
