"""Thin side shoots followed from the year they grew to now: their pitch at birth, now, what the bearer had, and their light. follow.py <name>=<preset>,<rows>,<seed>,<age>"""
import os, subprocess, sys
import numpy as np
sys.path[:0] = ["/var/tmp/beech-climb/a-beech-s-limbs-are-measured-against-scanned-beeches"]
from lives import D
for arg in sys.argv[1:]:
    name, spec = arg.split("=", 1); preset, rows, seed, age = spec.split(","); p = f"/var/tmp/beech-open/pull/f-{name}"
    if not os.path.exists(p + ".npz"):
        for s in (".seg", ".pull"):
            if os.path.exists(p + s): os.remove(p + s)
        subprocess.run(["/var/tmp/beech-try/target/ci/examples/beech_wood", preset, rows, seed, age, "--heights"], env=os.environ | {"TRY_TRACE": p}, check=True, capture_output=True)
        m = np.memmap(p + ".seg", D, "r"); born = [];
        for c in range(0, len(m), 4_000_000):
            b = np.array(m[c:c + 4_000_000]); born.append(b[(b["y"] == b["birth"]) | (b["y"] == b["birth"] + 1)])
        b = np.concatenate(born); last = np.array(m[-1:])["y"][0]; tail = np.array(m[max(0, len(m) - 1_500_000):]); e = tail[tail["y"] == last]
        np.savez(p + ".npz", b=b, e=e); del m
        for s in (".seg", ".pull"): os.remove(p + s)
    z = np.load(p + ".npz"); b, e = z["b"], z["e"]
    first = {}
    for i, k in enumerate(b["k"].tolist()): first.setdefault(k, i)
    pit = lambda r: np.degrees(np.arcsin(np.clip((r["tz"] - r["bz"]) / np.maximum(r["len"], 1e-6), -1, 1)))
    a = (e["flags"].astype(int) & 1) > 0; idx = {k: i for i, k in enumerate(e["k"].tolist())}
    s = np.flatnonzero(a & (e["order"] > 0) & (e["sec"] < np.pi * .012 ** 2) & (e["len"] > .02))
    s = s[[k in first for k in e["k"][s].tolist()]]
    r = e[s]; f = b[[first[k] for k in r["k"].tolist()]]; top = e["tz"].max()
    # The bearer: the first segment up the chain that is of a lower order.
    par = np.array([idx.get(k, -1) for k in e["pk"].tolist()]); q = par[s].copy()
    for _ in range(300):
        go = (q >= 0) & (e["order"][q] >= r["order"])
        if not go.any(): break
        q[go] = par[q[go]]
    bp = np.where(q >= 0, pit(e)[q], np.nan)
    now, then, w = pit(r), pit(f), r["len"].astype(float)
    def wm(v, c):
        o = np.argsort(v[c]); return v[c][o][np.searchsorted(np.cumsum(w[c][o]), w[c].sum() / 2)]
    print(f"== {name}: top {top:.1f}")
    for lo, hi, n in ((0, .6, "below .6"), (.6, 1.01, "above .6")):
        c = (r["tz"] / top >= lo) & (r["tz"] / top < hi)
        print(f"  {n}: {c.sum():6} segments, {w[c].sum():.0f} m | at birth {wm(then, c):4.0f}, now {wm(now, c):4.0f}, bearer now {wm(bp, c):4.0f} | light at birth {wm(f['lmid'].astype(float), c):.2f}, now {wm(r['lmid'].astype(float), c):.2f} | years since {wm((r['y'] - r['birth']).astype(float), c):.0f} | yearly length {wm(r['len'].astype(float), c):.2f} | outward share {np.mean(c):.2f}")
