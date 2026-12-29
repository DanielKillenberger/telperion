"""Where limbs end, read from points: reach from the trunk's axis at its foot and rise, by height of the end.
reach.py <folder of scans> <folder of grown trees>: the nine compared scans, never the fresh ones, and trees s3-<seed>-100.f32."""
import os, sys
os.environ["OMP_NUM_THREADS"] = "1"
from concurrent.futures import ProcessPoolExecutor
import numpy as np
from figures import limbs
from trace import Grown, Traced
from yardstick import AGAINST, ply


def points(n):
    p = ply(f"{sys.argv[1]}/{n}_float.ply") if "_" in n else Grown(f"{sys.argv[2]}/{n}-100.f32").points(1)
    return p - [*np.median(p[:, :2], 0), p[:, 2].min()]


def one(n):
    t = Traced(points(n)); h = t.at[:, 2].max(); _, _, L, _ = limbs(t, h)
    out = []
    for l in L:
        a, b = t.at[l["nodes"][0]], t.at[l["nodes"][-1]]
        d = np.hypot(*(b - a)[:2])
        out.append((b[2] / h, d / h, d, np.degrees(np.arctan2(b[2] - a[2], max(d, .05)))))
    return n, h, out


if __name__ == "__main__":
    sets = {"scans": list(AGAINST), "slow ageing": [f"s3-{s}" for s in range(4, 805, 100)]}
    with ProcessPoolExecutor(4) as pool:
        for name, ns in sets.items():
            v = np.array([x for _, _, o in pool.map(one, ns) for x in o])
            print(name, len(v), "limbs: reach m, quantiles .5 .9 max", np.round([*np.quantile(v[:, 2], [.5, .9]), v[:, 2].max()], 1), "share beyond .1 of the height %.2f, .13 %.2f" % ((v[:, 1] > .1).mean(), (v[:, 1] > .13).mean()), "rise foot to end", np.round(np.quantile(v[:, 3], [.25, .5, .75])))
            for lo, hi in ((0, .45), (.45, .6), (.6, .75), (.75, .9), (.9, 1.01)):
                q = v[(v[:, 0] >= lo) & (v[:, 0] < hi)]
                if len(q): print(f"  end at {lo}-{hi}: n {len(q)} reach m .5 {np.median(q[:, 2]):.1f} .9 {np.quantile(q[:, 2], .9):.1f}, of height .5 {np.median(q[:, 1]):.2f} .9 {np.quantile(q[:, 1], .9):.2f}, rise {np.median(q[:, 3]):.0f}")
