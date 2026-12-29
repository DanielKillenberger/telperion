"""Settings drawn at random over their whole range, one tree each in the open and among neighbours: which figures can go together.
wide.py <out.jsonl> <n> <seed> [center.json spread]"""
import json, os, sys
from concurrent.futures import ProcessPoolExecutor
sys.path[:0] = ["/var/tmp/beech-climb/s"]
import beech as B
import numpy as np
ROWS = B.ROWS | {"twigDroopLo": (-1, 3), "twigDroopHi": (-1, 4), "shootOrthotropy": (0, .3), "lateralAngleTarget": (-.6, 1.5), "lateralPitchHi": (-1, 1.5), "paAgingRate": (0, .025), "shootMaxM": (.4, 2)}
del ROWS["neighbourCloseness"]
def one(j):
    rows, seed, close = j
    t = B.grow((rows | {"neighbourCloseness": close}, seed, 100, "wood"))
    if t is None: return {"rows": rows, "close": close, "bad": 1}
    f = t["figures"]; m = lambda k: float(np.median(f[k])) if len(f.get(k, [])) else None
    return {"rows": rows, "close": close, "fig": {k: m(k) for k in f}}
if __name__ == "__main__":
    out, n, seed, *near = sys.argv[1:]; g = np.random.default_rng(int(seed)); lo, hi = np.array(list(ROWS.values())).T
    jobs = []
    for _ in range(int(n)):
        x = g.random(len(lo))
        r = {k: round(float(v), 5) for k, v in zip(ROWS, lo + (hi - lo) * x)}; s = int(g.integers(1000, 9999))
        jobs += [(r, s, 0.), (r, s, .968)]
    with ProcessPoolExecutor(int(os.environ.get("WORKERS", 4))) as p, open(out, "a") as f:
        for r in p.map(one, jobs): f.write(json.dumps(r) + "\n")
