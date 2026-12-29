"""The trial: a side shoot's aim rises with the light at its tip. steep.py <slope,mid>... : rise low and high, and what else moves"""
import json, os, sys
from concurrent.futures import ProcessPoolExecutor
sys.path[:0] = ["/var/tmp/beech-climb/s"]
import beech as B
import numpy as np
B.GROW = "/var/tmp/beech-open/beech_wood_steep"
BASES = {f"{n} {c}": json.load(open(f"/var/tmp/beech-open/s/{n}-{c}.json"))["traits"]["form"] for n in ("today", "new") for c in ("0", "968")}
for c in ("0", "968"):
    BASES[f"strong {c}"] = BASES[f"today {c}"] | {"tropism": 1.6, "tropismHi": 1.6, "lateralAngleTarget": .15, "lateralPitchHi": .15}
    BASES[f"flat {c}"] = BASES[f"new {c}"] | {"lateralAngleTarget": .15, "lateralPitchHi": .15, "boughUpturn": 0}
K = {"rise low": "rise of a shoot, lower crown", "rise high": "rise of a shoot, upper crown", "limb/trunk": "limb over trunk, low crown", "limb low": "limb length, low crown", "at trunk": "angle at the trunk", "outer": "angle, last third", "height": "height", "trunk": "breast", "width .5": "crown half width 0.5-0.6"}
def one(j):
    env, base, seed = j; os.environ["TRY_STEEP"] = env; t = B.grow((BASES[base], seed, 100, "wood"))
    return [np.nan] * len(K) if t is None else [float(np.median(t["figures"][k])) if len(t["figures"].get(k, [])) else np.nan for k in K.values()]
if __name__ == "__main__":
    PICK = os.environ["PICK"].split(","); jobs = [(e, b, s) for b in PICK for e in sys.argv[1:] for s in range(41, 50)]
    with ProcessPoolExecutor(4) as p: got = np.array(list(p.map(one, jobs))).reshape(len(PICK), -1, 9, len(K))
    print(f"{'':22}" + "".join(f"{k:>11}" for k in K))
    for b, g in zip(PICK, got):
        for e, x in zip(sys.argv[1:], g): print(f"{b:11}{e:11}" + "".join(f"{v:11.2f}" for v in np.nanmedian(x, 0)), "| high-low", np.round(np.nanmedian(x[:, 1] - x[:, 0])), np.sort(np.round(x[:, 1] - x[:, 0])))
