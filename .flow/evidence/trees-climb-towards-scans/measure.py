"""What `climb.py` reads from a tree: the beech's reader, quicker, and the
figures it lacks. `climb.py` puts that reader's folder on the path."""

import figures
import numpy as np
from figures import read
from scipy.spatial import ConvexHull

# Each family of figures counts once, however many figures it has.
FAMILIES = {
    "angles": ("angle at the trunk", "angle, middle third", "angle, last third"),
    "shoots": ("rise of a shoot, lower crown", "rise of a shoot, upper crown"),
    "forks": ("side branches a metre of limb", "thinner way over thicker"),
    "limbs": ("limbs a metre of crown", "gap around the trunk over even"),
    "lengths": tuple(f"limb length, {k} crown" for k in ("low", "middle", "high")),
    "thickness": tuple(f"limb over trunk, {k} crown" for k in ("low", "middle", "high")),
    "course": ("winding", "turning deg/m"),
    "trunk": tuple(f"trunk at {t / 10:.1f}" for t in range(1, 10)),
    "crown": tuple(f"crown half width {k / 10:.1f}-{(k + 1) / 10:.1f}" for k in range(10)),
    "balance": ("crown off its foot", "narrow sides over wide"),
    "fullness": ("wood a metre of limb", "twigs in a crown's cube"),
    "leader": ("strongest stem at 0.4", "strongest stem at 0.6"),
    "outline": ("side view filled", "steps in the outline"),
    "bough": ("reach of a lone bough",),
    "bole": ("clear bole m", "lowest limb m"),
    "size": ("height", "breast"),
}
FULL = FAMILIES["fullness"][1]
# A scan loses wood under some thickness nobody has measured. Read as points, our own
# wood is 1.3 times fuller with every twig seen and .9 to 1.1 with none under 5 mm: the middle.
SEEN = 1.1
# These count whatever the proof says: size matches the trees, and a scan that
# misses no twig would read ours fuller still.
ALWAYS = (*FAMILIES["size"], FULL)


def filled(wood):
    """How many 10 cm cells of a half-metre cube hold wood, the mean over the
    crown's cubes that hold any: a thicket and an airy crown draw alike as points."""
    up = wood[:, 2] - wood[:, 2].min()
    cell = np.floor(wood[up > 0.35 * up.max()] / 0.1).astype(np.int64) + 5000
    cell = np.unique(cell @ [100_000_000, 10_000, 1])
    x, y, z = cell // 100_000_000, cell // 10_000 % 10_000, cell % 10_000
    return len(cell) / len(np.unique(x // 5 * 100_000_000 + y // 5 * 10_000 + z // 5))


def celled(wood):
    """The wood's 20 cm cells, each once and in the reader's order: it keeps no
    more of the wood than this, and sorts whole rows to get there."""
    k = np.floor(wood / 0.2).astype(np.int64) + 1000
    k = np.unique(k @ [100_000_000, 10_000, 1])
    return (np.stack([k // 100_000_000, k // 10_000 % 10_000, k % 10_000], 1) - 1000 + 0.5) * 0.2


def long_axes(parent, at):
    """The reader's own axes, without those under a metre: no figure uses one,
    and a tree has tens of thousands."""
    n, up = len(at), parent.tolist()
    step = np.zeros(n)
    step[1:] = np.linalg.norm(at[1:] - at[parent[1:]], axis=1)
    step, carried = step.tolist(), step.tolist()
    for i in range(n - 1, 0, -1):
        carried[up[i]] += carried[i]
    on = [-1] * n
    for i in range(1, n):
        p = up[i]
        if on[p] < 0 or carried[i] > carried[on[p]]:
            on[p] = i
    ahead = step[:]
    for i in range(n - 1, -1, -1):
        if on[i] >= 0:
            ahead[i] += ahead[on[i]]
    out = long_axes.last = []
    long_axes.carried = carried
    for i in range(n):
        if i and (on[up[i]] == i or ahead[i] < figures.SIDE - 1e-9):
            continue
        run = [i] if i == 0 else [up[i], i]
        while on[run[-1]] >= 0:
            run.append(on[run[-1]])
        out.append(np.array(run))
    return out


figures.axes = long_axes


def measured(tree, wood):
    """The reader's figures and the ones it lacks: how steeply the shoots of one
    to two and a half metres rise from foot to tip, the wood on a metre of limb,
    how evenly the crown stands over its foot; and height and trunk."""
    told, top = read(tree, wood), tree.at[:, 2].max()
    low, high = FAMILIES["shoots"]
    shoots = {low: [], high: []}
    for a in long_axes.last[1:]:
        run = tree.at[a[-1]] - tree.at[a[0]]
        if np.linalg.norm(run) < figures.LIMB:
            shoots[high if tree.at[a[0], 2] > 0.6 * top else low].append(figures.rise(run))
    # How much wood a limb carries for its length: the beech's crown was too thin in it.
    trunk, wood_a_metre = set(long_axes.last[0].tolist()), []
    for a in long_axes.last[1:]:
        length = np.linalg.norm(np.diff(tree.at[a], axis=0), axis=1).sum()
        if a[0] in trunk and length >= figures.LIMB:
            wood_a_metre.append(long_axes.carried[a[1]] / length)
    told["figures"] |= shoots | {"wood a metre of limb": wood_a_metre}
    told["figures"] |= dict(zip(FAMILIES["balance"], balance(tree.at[0], wood, top)))
    told["figures"] |= dict(zip(FAMILIES["leader"], (strongest(tree, k * top) for k in (0.4, 0.6))))
    told["figures"] |= dict(zip(FAMILIES["outline"], outline(wood, top)))
    told["figures"][FULL] = [filled(wood)]
    told["figures"][FAMILIES["bole"][0]] = [bole(wood)]
    return sized(told)


def strongest(tree, height):
    """The share of the wood carried past a height that one stem carries: near 1
    where a trunk runs through the crown, a third where it divides into three."""
    z, up, carried = tree.at[:, 2], tree.parent, np.array(long_axes.carried)
    here = np.flatnonzero((z[1:] >= height) & (z[up[1:]] < height)) + 1
    return [float(carried[here].max() / carried[here].sum())] if len(here) else []


def outline(wood, top, cell=0.5, turns=6):
    """How closed the crown looks from the side, over so many sides: the share of
    the view's convex outline that holds wood, and how much the crown's width
    jumps from one half metre of height to the next, over its widest."""
    crown, full, steps = wood[wood[:, 2] > 0.25 * top], [], []
    for a in np.arange(turns) * np.pi / turns:
        x = crown[:, 0] * np.cos(a) + crown[:, 1] * np.sin(a)
        c = np.unique(np.floor(np.stack([x, crown[:, 2]], 1) / cell).astype(int), axis=0)
        hull = ConvexHull(c)
        # A hull through cells' corners, widened by half a cell on every side.
        full.append(len(c) / (hull.volume + hull.area / 2 + 1))
        wide = [np.ptp(row) + 1 if len(row := c[c[:, 1] == z, 0]) else 0 for z in range(c[:, 1].min(), c[:, 1].max() + 1)]
        steps.append(np.abs(np.diff(wide)).sum() / (2 * max(wide)))
    return [float(np.median(full))], [float(np.median(steps))]


def bole(wood, off=1.0, slab=0.5):
    """Metres of trunk with no crown about it: up to the first half metre of
    height in which over a quarter of the wood stands a metre off its middle.
    In metres, for as a share of the height a dwarf's is as good as a tree's."""
    c = np.unique(np.floor((wood - [0, 0, wood[:, 2].min()]) / 0.2).astype(int), axis=0) * 0.2
    level = (c[:, 2] / slab).astype(int)
    for k in range(1, level.max() + 1):
        here = c[level == k, :2]
        if len(here) and (np.hypot(*(here - np.median(here, 0)).T) > off).mean() > 0.25:
            return float(k * slab)
    return float(level.max() * slab)


def balance(foot, wood, top):
    """The reader's crown width is the middle of twelve sides round the crown's
    own middle, so a leaning or one-sided tree reads as a round one. Here: the
    crown's middle off the trunk's foot, over the height; and round that middle
    the third narrowest side over the third widest, in its lower and upper half."""
    k = np.unique(np.floor(wood / 0.2).astype(np.int64), axis=0)
    at = (k + 0.5) * 0.2
    crown = at[at[:, 2] >= 0.3 * top]
    middle = crown[:, :2].mean(0)
    off = crown[:, :2] - middle
    side = np.floor((np.arctan2(off[:, 1], off[:, 0]) / (2 * np.pi) + 0.5) * 12).astype(int) % 12
    far, band = np.hypot(*off.T), crown[:, 2] >= 0.6 * top
    even = []
    for b in (False, True):
        here = [far[(band == b) & (side == s)] for s in range(12)]
        reach = np.sort([np.quantile(h, 0.98) if len(h) else 0 for h in here])
        even.append(reach[2] / reach[9] if reach[9] else 0)
    return [float(np.hypot(*(middle - foot[:2])) / top)], [float(np.mean(even))]


def sized(tree):
    """Height, trunk and the lowest limb in metres beside the shares, as figures
    like any other."""
    foot = tree["figures"]["lowest limb"][0]
    tree["figures"][FAMILIES["bole"][1]] = [foot * tree["tree"]["height"]]
    for key in FAMILIES["size"]:
        v = tree["tree"][key]
        tree["figures"][key] = [v] if v == v else []
    return tree
