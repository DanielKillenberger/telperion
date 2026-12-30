"""What no climb may break, whatever it gains elsewhere.

Two limits hold for every species, both at what nineteen of twenty trees of
today's preset stay under:
metres of leafy twig for each leaf, and the share of the wood under 5 mm. A scan
sees neither. A species' file may ask for a third, `"parted": true`: no tree's
top stands parted into separate stems for longer than the most parted scan's of
the fitted half.

Leaf is not a limit but a cost: a crown with less of it than it should have
pays for what it lacks."""

import numpy as np
from scipy.ndimage import label
from scipy.spatial import ConvexHull, QhullError

TWIG, THIN, PARTED = "leafy twig a leaf", "wood under 5 mm", "top parted"
LEAFY = ("leaf over ground", "leaf in a cubic metre")
# Today's preset is read at these seeds, once, before a climb: so many, because
# one plane in forty has over ten times the thin wood of the middle one.
TODAY = tuple(range(41, 81))


def parted(p, clumps=2):
    """The share of the top, from 60 to 95 % of the height, whose metre cut
    across holds its wood in so many clumps, each at least a tenth of it."""
    top, told = p[:, 2].max(), []
    for z in np.arange(0.6 * top, 0.95 * top - 1, 1):
        q = p[(p[:, 2] >= z) & (p[:, 2] < z + 1), :2]
        if len(q) < 20:
            continue
        i, j = np.floor((q - q.min(0)) / 0.25).astype(int).T
        plan = np.zeros((i.max() + 1, j.max() + 1), bool)
        plan[i, j] = True
        size = np.bincount(label(plan, np.ones((3, 3)))[0].ravel())[1:]
        told.append((size >= 0.1 * size.sum()).sum() >= clumps)
    return float(np.mean(told)) if told else 0.0


def hull(p):
    try:
        return ConvexHull(p).volume if len(p) > 3 else 0.0
    except QhullError:
        return 0.0


def leaf(twig, area):
    """Leaf over the ground inside the crown's outline, and leaf in a cubic metre
    of crown: convex outlines, of the whole and of each metre of height, without
    the outermost hundredth of the leaf, as the beech's `thin_kit.py` reads them.
    The leaf is taken as even along the leafy twig."""
    if len(twig) < 9 or not area:
        return 0.0, 0.0
    at, up, long = twig[:, :2], twig[:, 2], twig[:, 3]
    far = np.hypot(*(at - np.average(at, axis=0, weights=long)).T)
    by = np.argsort(far)
    keep = far <= far[by][np.searchsorted(np.cumsum(long[by]), 0.99 * long.sum())]
    metre = np.floor(up[keep])
    crown = sum(hull(at[keep][metre == z]) for z in np.unique(metre))
    return area / max(hull(at[keep]), 1e-6), area / max(crown, 1e-6)


def held(tree, wood, said, leafy):
    """One grown tree's values; `said` is what `climb_wood` printed of it and
    `leafy` where its leafy twig stands."""
    twig, leaves, area = (float(v) for v in said.split()[2:5])
    length = np.linalg.norm(tree.at[1:] - tree.at[tree.parent[1:]], axis=1)
    thin = length[2 * tree.r1[1:] < 0.005].sum() / length.sum()
    told = {TWIG: twig / max(leaves, 1), THIN: float(thin), PARTED: parted(wood)}
    return told | dict(zip(LEAFY, leaf(leafy, area)))


def leafy(species, today):
    """The leaf a tree should carry: what was measured of the species, where its
    file names a cited value under `leaf`, else the middle one of today's trees."""
    told = species.get("leaf") or {n: np.median([t["held"][n] for t in today]) for n in LEAFY}
    return {n: round(float(v), 3) for n, v in told.items()}


def bare(trees, least):
    """How much leaf a set's middle tree lacks, as a share: it is added to the
    gap as it stands, for a leafless scan says nothing of a hollow crown."""
    lack = [1 - np.median([t["held"][n] for t in trees]) / v for n, v in least.items()]
    return float(np.mean(np.maximum(lack, 0)))


def over(trees, most):
    """How far a set of trees is over its limits, 0 where it keeps them all.
    Twig and thin wood are its middle tree's; a parted top is its worst tree's."""
    far = 0.0
    for name, limit in most.items():
        v = [t["held"][name] for t in trees]
        v = max(v) if name == PARTED else np.median(v)
        far += max(v / max(limit, 0.01) - 1, 0)
    return float(far)
