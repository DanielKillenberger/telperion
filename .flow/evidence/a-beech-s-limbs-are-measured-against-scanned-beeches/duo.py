"""Bare trees, one scale: forest scans and ours among neighbours above, open scans and ours in the open below. duo.py <out.jpg> <age> <name>=<rows.json>..."""
import json, os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
sys.path[:0] = ["/var/tmp/beech-climb/s"]
import beech as B
import numpy as np
from trace import Grown
import climb as C
from yardstick import ply
import matplotlib; matplotlib.use("Agg"); import matplotlib.pyplot as plt
os.makedirs("/tmp/bo/g", exist_ok=True)
load = lambda f: (lambda d: d.get("traits", {}).get("form", d))(json.load(open(f)))
out, age, *sets = sys.argv[1:]; sets = {n: load(f) for n, f in (a.split("=") for a in sets)}; k = 6 // len(sets) if len(sets) > 1 else 5
def pts(j):
    n, r, c, s = j; a = age if c or age != "100" else "70"
    if r is None: p = ply(s)
    else:
        stem = f"/tmp/bo/g/{os.getpid()}-{n}-{c}-{s}"; json.dump({"traits": {"form": r | {"neighbourCloseness": c}}}, open(stem + ".json", "w"))
        subprocess.run([B.GROW, "european-beech", stem + ".json", str(s), a, "--out", stem], check=True, capture_output=True); p = Grown(f"{stem}-{s}-{a}.f32").points(1); os.remove(f"{stem}-{s}-{a}.f32")
    p = p - [*np.median(p[:, :2], 0), p[:, 2].min()]; return p[:: max(len(p) // 300000, 1)]
F = ["/var/tmp/beech-scans/drought/trees/%s_float.ply" % i for i in ("2215_03", "2219_24", "2220_04")]; O = ["/var/tmp/beech-open/ply/2023-01-%s.ply" % i for i in ("13_74_000138", "13_74_000045", "12_65_64_000016")]
rows = [[("scan", None, 0, f) for f in fs] + [(n, r, c, s) for n, r in sets.items() for s in range(41, 41 + k)] for fs, c in ((F, .968), (O, 0.))]
with ThreadPoolExecutor(int(os.environ.get("T", 1))) as pool: got = [list(pool.map(pts, r)) for r in rows]
w, h = (12, 38) if age == "100" else (7, 22); fig, ax = plt.subplots(2, len(rows[0]), figsize=(2.3 * len(rows[0]), 2 * 2.3 * h / w / 2 + .8), sharey=True)
for a, r, g in zip(ax, rows, got):
    for b, j, p in zip(a, r, g):
        b.scatter(p[:, 0], p[:, 2], s=.1, c="#2b2622", lw=0); b.set_aspect("equal"); b.set_xlim(-w, w); b.set_ylim(0, h); b.set_title(j[0] + (" forest" if r is rows[0] else " open"), fontsize=11)
fig.tight_layout(); fig.savefig(out, dpi=70)
