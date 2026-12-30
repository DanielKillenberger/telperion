"""What a shoot's tilt goes with: the wood above it, its limb's length, its way
from the trunk, its order.

  shade.py <species.json> scans              every scan of the grown band
  shade.py <species.json> ours [rows.json]   three of our trees, from their own wood

Shoots are the reader's axes of 1 to 2.5 m. Prints each cause's thirds at four
heights, then what each does beside the others at the same height of the same
tree. Run with `python -I`."""

import json
import os
import subprocess
import sys
from concurrent.futures import ProcessPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import climb as C  # noqa: E402
import figures as F  # noqa: E402
import numpy as np  # noqa: E402
from measure import long_axes  # noqa: E402

HEIGHTS = ((0.2, 0.4), (0.4, 0.6), (0.6, 0.8), (0.8, 1.01))
TREE, HEIGHT, ABOVE, LIMB, WAY, ORDER, BEARER, RISE = range(8)
CAUSES = {"wood above": ABOVE, "limb length": LIMB, "way from the trunk": WAY, "order": ORDER}


def length(at, run):
    return np.linalg.norm(np.diff(at[run], axis=0), axis=1).sum()


def shoots(tree, name):
    """A row a shoot. `wood above`: 20 cm cells in a cone of 45 degrees over it,
    a stand-in for shade in a scan without leaves."""
    at, top = tree.at, tree.at[:, 2].max()
    axes = long_axes(tree.parent, at)
    on, order, limb, way = {}, [0], [0], [0.0]
    for i, a in enumerate(axes):
        on |= {int(n): i for n in a[1 if i else 0 :]}
    out = []
    crown = at[at[:, 2] > 0.15 * top]
    cells = np.unique(np.floor(crown / 0.2).astype(int), axis=0) * 0.2 + 0.1
    for i, a in enumerate(axes[1:], 1):
        o = on.get(int(a[0]), 0)
        bearer = axes[o]
        j = int(np.flatnonzero(bearer == a[0])[0]) if a[0] in bearer else 0
        order.append(order[o] + 1)
        limb.append(limb[o] if o else i)
        way.append(way[o] + length(at, bearer[: j + 1]) if o else 0.0)
        run = at[a[-1]] - at[a[0]]
        if np.linalg.norm(run) >= F.LIMB:
            continue
        low, high = bearer[max(j - 3, 0)], bearer[min(j + 3, len(bearer) - 1)]
        middle = at[a[len(a) // 2]]
        off = cells - middle
        off = off[off[:, 2] > 0.3]
        above = (np.hypot(off[:, 0], off[:, 1]) < off[:, 2]).sum()
        tilt = F.rise(at[high] - at[low]) if low != high else np.nan
        whole = length(at, axes[limb[i]])
        out.append((name, middle[2] / top, above, whole, way[i], order[i], tilt, F.rise(run)))
    return np.array(out, float).reshape(-1, 8)


def scan(job):
    name, path = job
    p = C.Y.ply(path)
    p -= [*np.median(p[:, :2], 0), p[:, 2].min()]
    return shoots(C.Traced(p), name)


def ours(job):
    species, rows, seed, age = job
    stem = f"{C.WORK}/shade-{os.getpid()}"
    family = json.load(open(species["start"]))
    family["traits"]["form"] |= species["fixed"] | rows
    with open(stem + ".json", "w") as f:
        json.dump(family, f)
    call = [C.GROW, "ordinary", stem + ".json", str(seed), str(age), "--out", stem]
    subprocess.run(call, check=True, capture_output=True)
    path = f"{stem}-{seed}-{age}.f32"
    tree = C.Grown(path)
    os.remove(path)
    os.remove(path[:-3] + "twig")
    return shoots(tree, seed)


def middle(x):
    return f"{np.median(x):5.0f}" if len(x) >= 15 else "    -"


def beside(a):
    """Degrees a cause turns a shoot by for one spread of its own, all four side
    by side, against shoots within a fortieth of the tree's height."""
    x = np.c_[np.log1p(a[:, ABOVE]), np.log(a[:, LIMB]), np.log1p(a[:, WAY]), a[:, ORDER]]
    y, at = a[:, RISE].copy(), (a[:, HEIGHT] * 40).astype(int)
    for k in np.unique(at):
        x[at == k] -= x[at == k].mean(0)
        y[at == k] -= y[at == k].mean()
    return np.linalg.lstsq(x / np.maximum(x.std(0), 1e-9), y, rcond=None)[0]


def tell(a):
    a = a[a[:, HEIGHT] >= HEIGHTS[0][0]]
    trees = np.unique(a[:, TREE])
    print(f"{len(trees)} trees, {len(a)} shoots; middle rise in degrees, thirds from least to most")
    bands = [a[(a[:, HEIGHT] >= lo) & (a[:, HEIGHT] < hi)] for lo, hi in HEIGHTS]
    for (lo, hi), b in zip(HEIGHTS, bands):
        line = f"{lo:.1f}-{min(hi, 1):.1f} all {middle(b[:, RISE])} bearer {middle(b[np.isfinite(b[:, BEARER]), BEARER])}"
        for name, c in list(CAUSES.items())[:3]:
            thirds = np.array_split(b[np.argsort(b[:, c], kind="stable"), RISE], 3)
            line += f" | {name}" + "".join(middle(t) for t in thirds)
        print(line)
    each = np.array([beside(a[a[:, TREE] == t]) for t in trees])
    for name, w in zip(CAUSES, each.T):
        print(f"{name:20}{np.median(w):6.1f} degrees a spread; lowers in {(w < 0).sum()} of {len(w)} trees")


if __name__ == "__main__":
    path, what, *rest = sys.argv[1:]
    species = json.load(open(path))
    band = C.Band(species, species["bands"][1])
    with ProcessPoolExecutor(2) as pool:
        if what == "scans":
            jobs = [(i, f"{species['ply']}/{t['id']}.ply") for i, t in enumerate(band.fit + band.unseen)]
            told = pool.map(scan, jobs)
        else:
            rows = json.load(open(rest[0])) if rest else {"rows": {}, "ages": species["start_ages"]}
            told = pool.map(ours, [(species, rows["rows"], s, rows["ages"]["grown"]) for s in (11, 12, 13)])
        tell(np.concatenate(list(told)))
