"""Our trees by the reader of the scans. ours.py <seeds,> <name>=<rows.json>[+row=value...]:<place>:<age> ..."""
import json, os, subprocess, sys
import numpy as np
from concurrent.futures import ProcessPoolExecutor
sys.path.insert(0, "/var/tmp/boughs")
from prof import wood
E = os.environ.get("ENGINE", "/var/tmp/boughs/leaf_place")
PLACE = {**{f"f{h}": dict(neighbourCloseness=.968, neighbourHeight=h/100) for h in range(50,101,5)}, "f": dict(neighbourCloseness=.968, neighbourHeight=.6), "h": dict(neighbourCloseness=.6, neighbourHeight=.6), "l": dict(neighbourCloseness=0., neighbourHeight=.6)}
def grow(j):
    n, rows, seed, age = j; t = f"/var/tmp/boughs/w-{os.getpid()}"
    json.dump({"traits": {"form": rows}}, open(t + ".json", "w"))
    try: o = subprocess.run([E, t + ".json", str(seed), str(age), t + ".l", "european-beech", t + ".w"], capture_output=True, text=True, timeout=80)
    except subprocess.TimeoutExpired: return None
    if o.returncode: return None
    d = wood(t + ".w", n); L = np.fromfile(t + ".l", "<f4").reshape(-1, 4); d["leaf"] = float(o.stdout.split()[1]); d["rows"] = n; return d
def shape(d):
    """top: the radius in the top twentieth, tenth and fifth over the widest; wide: the widest over the height; at: where."""
    r = np.array(d["r"]); m = np.nanmax(r[4:]); k = np.nan_to_num(r)
    base = next((i for i in range(20) if k[i] > .5 * m), 0) / 20
    return [d["H"], m / d["H"], k[19] / m, k[18] / m, k[16] / m, k[14] / m, k[12] / m, k[10] / m, np.nanargmax(r[4:] ) / 20 + .225, base, d.get("leaf", 0)]
HEAD = f"{'':34}   n tall wide/H  | radius over widest at .975 .925 .825 .725 .625 .525 | widest at, base, leaf"
def show(n, g): print(f"{n:34} {len(g):3d} " + " ".join(f"{x:6.2f}" for x in np.nanmedian([shape(d) for d in g], 0)), flush=True)
if __name__ == "__main__":
    seeds = [int(x) for x in sys.argv[1].split(",")]; sets = {}
    for a in sys.argv[2:]:
        n, r = a.split("=", 1); r, p, y = r.rsplit(":", 2); f, *more = r.split("+"); rows = json.load(open(f)) if f else {}
        sets[n] = (rows | {k: float(v) for k, v in (m.split("=") for m in more)} | PLACE[p], int(y))
    jobs = [(n, r, s, y) for n, (r, y) in sets.items() for s in seeds]
    print(HEAD)
    if os.path.exists("/var/tmp/boughs/prof.json"):
        P = json.load(open("/var/tmp/boughs/prof.json")); old = [d for d in P if d["name"][0:4] in ("2214", "2215", "2218", "2219", "2220", "2221")]
        show("scans, half open, 16 to 20 m", [d for d in P if d["name"].startswith("2023") and d["H"] < 20]); show("scans, half open, 20 to 25 m", [d for d in P if d["name"].startswith("2023") and d["H"] > 20])
        for lo, hi in ((0, 30.4), (30.4, 34), (34, 50)): show(f"scans, forest, {lo} to {hi} m", [d for d in old if lo <= d["H"] < hi])
    with ProcessPoolExecutor(8) as ex: got = list(ex.map(grow, jobs))
    for i, n in enumerate(sets): show(n, [d for d in got[i * len(seeds):(i + 1) * len(seeds)] if d])
