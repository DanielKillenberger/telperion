"""How far a grown beech's limbs are from scanned ones, by one reader for both.

  yardstick.py read <points.ply|grown.f32> <out.json> [seed] [thinnest] [shadow]
  yardstick.py true <grown.f32> <out.json>
  yardstick.py prove <folder>            readings of ours against what is true
  yardstick.py table <folder> <set>...   each set against the scans

A grown tree is read as points too (`trace.Grown.points`); `true` reads its own
nodes and radii instead. Readings are kept in one folder: `scan-*.json`,
`<set>-*.json`, and for the proof `true-*.json`, `plain-*.json` (all drawn wood)
and `hard-*.json` (thinnest 0.005, shadow 0.3).
Needs numpy and scipy. Run with `python -I`.
"""

import glob
import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from figures import BOUGH, read  # noqa: E402
from trace import Grown, Traced  # noqa: E402

# The first three had been looked at and belong here. The other six were drawn
# with random.Random(1) before any figure was read, drawing again until every
# stand had one or two trees in this half.
AGAINST = ("2215_03", "2219_24", "2220_04", "2221_01", "2215_10", "2214_30", "2218_21", "2214_27", "2218_16")
UNSEEN = ("2214_03", "2215_17", "2218_14", "2219_13", "2219_04", "2220_03", "2220_01", "2221_14", "2221_20")
# A figure is kept when it comes back from the points within this share of the
# scans' own spread (set before the proof was run), on at least this share of
# the trees that have it. A set enters a figure with as large a share.
BACK = 0.5
MOST = 0.8
Q = np.linspace(0.02, 0.98, 49)


def ply(path):
    raw = open(path, "rb").read()
    head, body = raw.split(b"end_header\n", 1)
    n = int(head.split(b"element vertex ")[1].split()[0])
    assert head.count(b"property float") == 3
    return np.frombuffer(body, "<f4", n * 3).reshape(-1, 3).astype(float)


def pooled(trees, figure):
    """Values and weights: each tree counts once, however many limbs it has."""
    sets = [t["figures"][figure] for t in trees if t["figures"][figure]]
    if not sets:
        return np.empty(0), np.empty(0)
    return np.concatenate(sets), np.concatenate([np.full(len(s), 1 / len(s)) for s in sets])


def quantiles(v, w, q):
    by = np.argsort(v)
    at = np.cumsum(w[by]) - w[by] / 2
    return np.interp(np.asarray(q) * w.sum(), at, v[by])


def spread(v, w):
    middle = np.average(v, weights=w)
    return max(np.sqrt(np.average((v - middle) ** 2, weights=w)), 0.01)


def gap(a, b, figure, scale):
    """The earth mover's distance between two sets of trees, over `scale`."""
    a, b = pooled(a, figure), pooled(b, figure)
    if not len(a[0]) or not len(b[0]):
        return np.nan
    return np.abs(quantiles(*a, Q) - quantiles(*b, Q)).mean() / scale


def held(folder, name, only=None):
    files = sorted(glob.glob(f"{folder}/{name}-*.json"))
    if only:
        files = [f for f in files if any(o in f for o in only)]
    return [json.load(open(f)) for f in files]


def scales(folder):
    scans = held(folder, "scan", AGAINST)
    out = {}
    for figure in scans[0]["figures"]:
        v, w = pooled(scans, figure)
        out[figure] = spread(v, w) if len(v) > 2 else np.nan
    return out


def prove(folder):
    true, scale = held(folder, "true"), scales(folder)
    print(f"{'':34}{'true':>9}{'read':>9}{'error':>8}{'shadow':>9}{'error':>8}")
    kept = []
    for figure, by in scale.items():
        told = [
            f"{figure:34}{quantiles(*pooled(true, figure), 0.5):9.3g}"
            if len(pooled(true, figure)[0])
            else f"{figure:34}{'-':>9}"
        ]
        errors, back = [], []
        whole = [t for t in true if t["figures"][figure]]
        for name in ("plain", "hard"):
            each = [gap([a], [b], figure, by) for a, b in zip(held(folder, name), true)]
            each = [e for e in each if e == e]
            back.append(len(each))
            v = pooled(held(folder, name), figure)
            errors.append(np.mean(each) if each else np.nan)
            told.append(f"{quantiles(*v, 0.5) if len(v[0]) else np.nan:9.3g}{errors[-1]:8.2f}")
        enough = len(whole) >= MOST * len(true) and min(back) >= MOST * len(whole)
        good = enough and all(e <= BACK for e in errors)
        kept += [figure] * good
        print("".join(told), f"  back {back[0]} and {back[1]} of {len(whole)}", "" if good else "  dropped")
    json.dump(kept, open(f"{folder}/kept.json", "w"))
    course(folder, true)


def course(folder, true):
    """How thin a limb may be for its course to be read."""
    print("\nour limbs by true thickness: found, and the angle's error in degrees (median, 90 %)")
    rows = []
    for a, b in zip(true, held(folder, "plain")):
        feet = np.array([l["foot_at"] + l["early"] for l in b["tree"]["limbs"]])
        for l in a["tree"]["limbs"]:
            off = feet - (l["foot_at"] + l["early"])
            far = np.linalg.norm(off[:, :3], axis=1) + np.linalg.norm(off[:, 3:], axis=1)
            k = far.argmin()
            other = b["tree"]["limbs"][k]
            rows.append(
                (l["thick"], far[k] < 1.2, *(abs(l[n] - other[n]) for n in ("near", "middle", "outer")))
            )
    rows = np.array(rows, float)
    for lo, hi in (
        (0, 0.01),
        (0.01, 0.015),
        (0.015, 0.02),
        (0.02, 0.03),
        (0.03, 0.05),
        (0.05, 0.08),
        (0.08, 1),
    ):
        k = rows[(rows[:, 0] >= lo) & (rows[:, 0] < hi)]
        if len(k):
            f = k[k[:, 1] > 0]
            e = (
                [f"{np.median(f[:, c]):.0f} ({np.quantile(f[:, c], 0.9):.0f})" for c in (2, 3, 4)]
                if len(f)
                else ""
            )
            print(
                f"  {100 * lo:4.1f}-{100 * hi:5.1f} cm  {len(k):4d} limbs, {k[:, 1].mean():.2f} found, at the trunk, middle, last third: {e}"
            )


def middle(gaps):
    gaps = [g for g in gaps if g == g]
    return np.median(gaps) if gaps else np.nan


def table(folder, names):
    kept, scale = json.load(open(f"{folder}/kept.json")), scales(folder)
    against, unseen = held(folder, "scan", AGAINST), held(folder, "scan", UNSEEN)
    sets = {n: held(folder, n) for n in names}
    show = lambda t, f: (
        "/".join(f"{x:.3g}" for x in quantiles(*pooled(t, f), (0.1, 0.5, 0.9)))
        if len(pooled(t, f)[0])
        else "-"
    )
    print(
        "10/50/90 %, and the gap of one tree to the scans compared against (median tree); the mean holds unmarked figures only"
    )
    print(
        f"{'':32}{'scans':>20}{'itself':>7}{'unseen':>20}{'gap':>6}"
        + "".join(f"{n:>22}{'gap':>6}" for n in names)
    )
    total = {n: [] for n in ("itself", "unseen", *names)}
    for f in kept + [f for f in scale if f not in kept]:
        single = lambda trees: middle([gap([t], against, f, scale[f]) for t in trees])
        rest = [gap([t], against[:k] + against[k + 1 :], f, scale[f]) for k, t in enumerate(against)]
        told = {
            "itself": middle(rest),
            "unseen": single(unseen),
            **{n: single(t) for n, t in sets.items()},
        }
        # The mean is over the figures that every set has.
        have = [np.mean([bool(t["figures"][f]) for t in s]) for s in (against, unseen, *sets.values())]
        counts = bool(f in kept and min(have) >= MOST)
        for n, g in told.items():
            total[n] += [g] * counts
        line = f"{f:32}{show(against, f):>20}{told['itself']:7.2f}{show(unseen, f):>20}{told['unseen']:6.2f}"
        print(
            line + "".join(f"{show(t, f):>22}{told[n]:6.2f}" for n, t in sets.items()),
            "" if counts else "  too few trees" if f in kept else "  dropped",
        )
    print(
        "MEAN GAP", {n: round(float(np.mean(g)), 2) for n, g in total.items()}, "over", len(total["itself"])
    )
    for n, t in {"against": against, "unseen": unseen, **sets}.items():
        if not t:
            continue
        high, thick, jut = (np.sort([x["tree"][k] for x in t]) for k in ("height", "breast", "jut"))
        count = np.median([len(x["tree"]["limbs"]) for x in t])
        print(
            f"{n:8} height {high[0]:.1f}-{high[-1]:.1f} m, trunk {100 * thick[0]:.0f}-{100 * thick[-1]:.0f} cm,",
            end=" ",
        )
        print(
            f"limbs {count:.0f}, a clear bough {(jut >= BOUGH).sum()} of {len(jut)}, juts {np.round(jut, 2)}"
        )


if __name__ == "__main__":
    what, path, *rest = sys.argv[1:]
    if what in ("read", "true"):
        out, *more = rest
        if what == "true":
            grown = Grown(path)
            told = read(grown, grown.wood())
        else:
            if path.endswith(".ply"):
                p = ply(path)
                p -= np.median(p, 0)
            else:
                seed, thinnest, shadow = (float(m) for m in (more + ["1", "0", "0"][len(more) :]))
                p = Grown(path).points(int(seed), thinnest, shadow)
            p -= [0, 0, p[:, 2].min()]
            told = read(Traced(p), p)
        json.dump(told, open(out, "w"), default=float)
    elif what == "prove":
        prove(path)
    else:
        table(path, rest)
