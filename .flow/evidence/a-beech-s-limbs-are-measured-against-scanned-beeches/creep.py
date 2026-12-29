"""Creep on nine seeds, beech and plane, with the spread. creep.py <values>"""
import json, os, subprocess, sys
from concurrent.futures import ProcessPoolExecutor
sys.path[:0] = ["/var/tmp/beech-climb/s"]
import beech as B, climb as C
from trace import Grown
import numpy as np
from steep import BASES, K
S = "/var/tmp/beech-open/s/"
def one(j):
    b, c, s = j; stem = f"{B.WORK}/k{os.getpid()}"; plane = b.startswith("plane"); age = "61" if plane else "100"
    if plane: d = json.load(open(S + b + ".json")); d["traits"]["wood"]["creepRatio"] = c
    else: d = {"traits": {"form": BASES[b], "wood": {"creepRatio": c}}}
    json.dump(d, open(stem + ".json", "w"))
    r = subprocess.run(["/var/tmp/beech-climb/beech_wood", "ordinary" if plane else "european-beech", stem + ".json", str(s), age, "--out", stem], capture_output=True, text=True)
    if r.returncode: print(r.stderr[-200:]); return [np.nan] * len(K)
    f = f"{stem}-{s}-{age}.f32"; t = Grown(f); os.remove(f); t = C.measured(t, C.celled(t.wood()))
    return [float(np.median(t["figures"][k])) if len(t["figures"].get(k, [])) else np.nan for k in K.values()]
if __name__ == "__main__":
    bs, cs, n = sys.argv[1].split(","), [float(x) for x in sys.argv[2].split(",")], 9; jobs = [(b, c, s) for b in bs for c in cs for s in range(41, 41 + n)]
    with ProcessPoolExecutor(4) as p: g = np.array(list(p.map(one, jobs))).reshape(len(bs), len(cs), n, len(K))
    print(f"{'':28}" + "".join(f"{k:>11}" for k in K))
    for b, x in zip(bs, g):
        for c, y in zip(cs, x): print(f"{b:16} creep {c:4}" + "".join(f"{v:11.2f}" for v in np.nanmedian(y, 0)), "| high-low", np.round(np.nanmedian(y[:, 1] - y[:, 0])), np.sort(np.round(y[:, 1] - y[:, 0])))
