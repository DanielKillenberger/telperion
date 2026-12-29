"""Which step refuses a living tip its shoot, and what the year's growth is spent on. tipwhy.py: needs the build with TRY_TIPS."""
import glob, os, subprocess
from concurrent.futures import ThreadPoolExecutor
import numpy as np
B, T = "/var/tmp/beech-try/target/ci/examples/beech_wood", "/tmp/beechtips/"
W = {"TRY_TOP": "age", "TRY_GAP": ".13"}
ARMS = {"t-neither": W, "t-both": W | {"TRY_SPACE": "strike+pull", "TRY_LAM": ".3"}, "t-mid": {"TRY_TOP": ".6"}}
os.makedirs(T, exist_ok=True)


def go(j):
    n, s = j
    p = f"{T}{n}-{s}"
    if not os.path.exists(p + ".year"):
        subprocess.run([B, "european-beech", f"/var/tmp/beech-trace/{n}-{s}.json", str(s), "100"], env=os.environ | ARMS[n] | {"TRY_TIPS": p}, check=True, capture_output=True)
    tips = np.fromfile(p + ".tips", "<f4").reshape(-1, 14)
    year, pipes = np.loadtxt(p + ".year"), np.loadtxt(p + ".pipes")
    return n, tips, year, pipes


with ThreadPoolExecutor(3) as pool:
    got = list(pool.map(go, [(n, s) for n in ARMS for s in (4, 104, 504)]))
for n in ARMS:
    print("\n==", n)
    print("side tips, five years to: n | refused before the sharing, under 1 cm, grew | possible cm; share of it at even scale, scale; got cm quantiles .1 .5 .9 | under a tenth of possible")
    for y in (40, 60, 80, 100):
        v = []
        for m, t, _, _ in got:
            if m != n: continue
            a = t[(t[:, 0] > y - 5) & (t[:, 0] <= y) & (t[:, 1] > 0)]
            k = a[:, 8]; c = a[k > 0]
            v.append([len(a) / 5, (k == 0).mean(), (k == 1).mean(), (k == 2).mean(), 100 * c[:, 9].mean(), np.median(c[:, 10]), *(100 * np.quantile(c[:, 11], [.1, .5, .9])), (c[:, 11] < .1 * c[:, 9]).mean()])
        m = np.median(v, 0)
        print(f"  {y}: {m[0]:.0f} | {m[1]:.2f} {m[2]:.2f} {m[3]:.2f} | {m[4]:.0f} {m[5]:.2f} | {m[6]:.1f} {m[7]:.1f} {m[8]:.1f} | {m[9]:.2f}")
    print("kgC a year: to grow with, spent | on the trunk, old side wood, new wood, new leaf and fine wood | scale | share were wood only pipes: trunk and side | bearer shoots, leaf on new axes m2")
    for y in (20, 40, 60, 80, 100):
        v = []
        for m, _, q, p in got:
            if m != n: continue
            q = q[(q[:, 0] > y - 5) & (q[:, 0] <= y)]; p = p[(p[:, 0] > y - 5) & (p[:, 0] <= y)]
            if len(q): v.append([q[:, 1].mean(), q[:, 2].mean(), q[:, 7].mean(), q[:, 8].mean(), q[:, 9].mean(), q[:, 3].mean(), np.median(q[:, 5]), (p[:, 2] - p[:, 1]).mean(), (p[:, 4] - p[:, 3]).mean(), q[:, 13].mean(), q[:, 14].mean(), q[:, 6].mean(), q[:, 10].mean() / (q[:, 10] + q[:, 11]).mean()])
        m = np.median(v, 0)
        print(f"  {y}: {m[0]:.2f} {m[1]:.2f} | {m[2]:.2f} {m[3]:.2f} {m[4]:.3f} {m[5]:.2f} | {m[6]:.2f} | wood in all {m[7]:.2f}, as pipes {m[8]:.2f} | {m[9]:.0f} {m[10]:.2f} | saturated {m[11]:.2f}, tips' part of the weight {m[12]:.2f}")
