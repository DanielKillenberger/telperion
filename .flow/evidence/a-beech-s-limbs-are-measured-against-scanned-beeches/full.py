"""How full of wood a crown is: 10 cm cells with wood in a half-metre cube, scans and ours (the plane's builder's count). full.py [name=rows.json...]"""
import glob, json, os, subprocess, sys
from concurrent.futures import ProcessPoolExecutor
sys.path[:0] = ["/var/tmp/beech-climb/s"]
import beech as B
import numpy as np
from trace import Grown
from yardstick import ply
SEEN = 1.1
def filled(wood):
    up = wood[:, 2] - wood[:, 2].min()
    cell = np.floor(wood[up > 0.35 * up.max()] / 0.1).astype(np.int64) + 5000
    cell = np.unique(cell @ [100_000_000, 10_000, 1]); x, y, z = cell // 100_000_000, cell // 10_000 % 10_000, cell % 10_000
    return len(cell) / len(np.unique(x // 5 * 100_000_000 + y // 5 * 10_000 + z // 5))
def one(j):
    if isinstance(j, str): return filled(ply(j))
    r, s, a = j; stem = f"{B.WORK}/f{os.getpid()}"; json.dump({"traits": {"form": r}}, open(stem + ".json", "w"))
    subprocess.run([B.GROW, "european-beech", stem + ".json", str(s), str(a), "--out", stem], check=True, capture_output=True); f = f"{stem}-{s}-{a}.f32"
    g = Grown(f); os.remove(f); return filled(g.wood()) * SEEN
if __name__ == "__main__":
    S = {"compared forest scans": ["/var/tmp/beech-scans/drought/trees/%s_float.ply" % n for n in __import__("yardstick").AGAINST], "fresh forest scans": sorted(glob.glob("/var/tmp/beech-scans/fresh/*_float.ply")),
         "open scans (fit)": [f for f in sorted(glob.glob("/var/tmp/beech-open/ply/*.ply")) if not any(u in f for u in ("74_000068", "20_000023", "74_000036"))]}
    load = lambda f: (lambda d: d.get("traits", {}).get("form", d))(json.load(open(f)))
    for a in sys.argv[1:]:
        n, f = a.split("="); r = load(f)
        for p, c, y in (("forest", .968, 100), ("open", 0., 70)): S[f"{n} {p} {y}"] = [(r | {"neighbourCloseness": c}, s, y) for s in range(41, 45)]
    if os.environ.get("NOSCANS"): S = {k: v for k, v in S.items() if "scans" not in k}
    with ProcessPoolExecutor(4) as p:
        got = {k: p.map(one, v) for k, v in S.items()}
        for k, v in got.items(): print(f"{k:28}", np.round(sorted(v), 1), flush=True)
