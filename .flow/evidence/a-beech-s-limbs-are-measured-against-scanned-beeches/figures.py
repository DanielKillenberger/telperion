"""What is read of one tree's limbs, by one definition for a scan and a grown
tree. Heights and lengths are shares of the tree's height."""

import numpy as np

# None of our limbs this long is under 3 cm thick, down to where a course is
# readable; a scan cannot show 3 cm itself, so length stands for it on both.
LIMB = 2.5
SIDE = 1.0
FLOOR = 0.08
TENTHS = np.arange(1, 10) / 10
BOUGH = 0.4


def rise(run):
    return np.degrees(np.arctan2(run[2], np.hypot(run[0], run[1])))


def above(parent, at):
    """Metres of wood each node carries, itself included."""
    step = np.zeros(len(at))
    step[1:] = np.linalg.norm(at[1:] - at[parent[1:]], axis=1)
    for i in range(len(at) - 1, 0, -1):
        step[parent[i]] += step[i]
    return step


def axes(parent, at):
    """Every axis as its nodes from the foot: at a fork the axis goes on into
    the child that carries most wood. The first is the trunk."""
    carried = above(parent, at)
    on = np.full(len(at), -1)
    for i in range(1, len(at)):
        p = parent[i]
        if on[p] < 0 or carried[i] > carried[on[p]]:
            on[p] = i
    out = []
    starts = [0] + [i for i in range(1, len(at)) if on[parent[i]] != i]
    for i in starts:
        run = [i] if i == 0 else [parent[i], i]
        while on[run[-1]] >= 0:
            run.append(on[run[-1]])
        out.append(np.array(run))
    return out


def smooth(line, step=0.1, over=0.5):
    """The line at even steps, each the mean of the half metre about it."""
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(line, axis=0), axis=1))]
    if s[-1] < step:
        return line, s
    to = np.linspace(0, s[-1], max(int(s[-1] / step), 2) + 1)
    even = np.stack([np.interp(to, s, line[:, k]) for k in range(3)], 1)
    half = int(over / step / 2)
    total = np.cumsum(np.vstack([np.zeros(3), even]), 0)
    i = np.arange(len(even))
    reach = np.minimum(half, np.minimum(i, len(even) - 1 - i))
    soft = (total[i + reach + 1] - total[i - reach]) / (2 * reach + 1)[:, None]
    return soft, np.r_[0, np.cumsum(np.linalg.norm(np.diff(soft, axis=0), axis=1))]


def thickness(tree, nodes, lo, hi, line_s):
    """The median ring over stretches of 0.3 m between two distances."""
    seen = []
    for a in np.arange(lo, hi - 0.01, 0.3):
        k = nodes[(line_s >= a - 0.06) & (line_s <= a + 0.36)]
        seen.append(tree.across(k) if len(k) else np.nan)
    seen = [d for d in seen if d == d]
    return float(np.median(seen)) if seen else np.nan


def limbs(tree, top):
    """The trunk's nodes, and every limb of `LIMB` metres or more with its figures."""
    at = tree.at
    all_axes = axes(tree.parent, at)
    trunk = all_axes[0]
    core, _ = smooth(at[trunk])
    trunk_s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(at[trunk], axis=0), axis=1))]
    on_trunk = {n: k for k, n in enumerate(trunk)}
    sides = {}
    for a in all_axes[1:]:
        if np.linalg.norm(np.diff(at[a], axis=0), axis=1).sum() >= SIDE:
            sides[a[0]] = sides.get(a[0], 0) + 1
    out = []
    for nodes in all_axes[1:]:
        k = on_trunk.get(nodes[0])
        if k is None:
            continue
        line, s = smooth(at[nodes])
        if s[-1] < LIMB:
            continue
        under = thickness(tree, trunk, trunk_s[k] - 1.0, trunk_s[k] - 0.1, trunk_s)
        clear = 0.5 * under if under == under else 0.1
        near = np.abs(core[:, 2] - line[:, 2, None]).argmin(1)
        off = np.hypot(*(line - core[near])[:, :2].T)
        out_at = int(np.argmax(off > clear + 0.03)) if (off > clear + 0.03).any() else 0
        foot = s[out_at]
        half = min(int(np.searchsorted(s, foot + 0.5)), len(line) - 1)
        if half <= out_at or s[-1] - foot < 1:
            continue
        third = lambda f: int(np.searchsorted(s, foot + (s[-1] - foot) * f).clip(0, len(line) - 1))
        # Only as far as half the length: further out a scanned limb runs into a
        # plate of twigs, where its own line is one of many.
        half_way = third(0.5)
        run = np.diff(line[out_at : half_way + 1], axis=0)
        run = run / np.maximum(np.linalg.norm(run, axis=1), 1e-9)[:, None]
        # Turning over half metres, so that the smoothing's own steps say nothing.
        inner = s[half_way] - foot
        turn = np.degrees(np.arccos(np.clip((run[:-5:5] * run[5::5]).sum(1), -1, 1)))
        node_s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(at[nodes], axis=0), axis=1))]
        length = s[-1] - foot
        way = line[half_way] - core[near[0]]
        out.append(
            {
                "nodes": nodes,
                "foot": at[nodes[0], 2] / top,
                "early": line[int(np.searchsorted(s, 1.5))].tolist(),
                "length": length / top,
                "metres": length,
                "near": rise(line[half] - line[out_at]),
                "middle": rise(line[third(2 / 3)] - line[third(1 / 3)]),
                "outer": rise(line[-1] - line[third(2 / 3)]),
                "way": np.degrees(np.arctan2(way[1], way[0])),
                "sides": sum(sides.get(n, 0) for n in nodes[1:]) / length,
                "thick": thickness(tree, nodes, foot, foot + 1, node_s),
                "under": under,
                "winding": inner / max(np.linalg.norm(line[half_way] - line[out_at]), 1e-6) - 1,
                "turning": turn.sum() / inner,
            }
        )
    return trunk, trunk_s, out, all_axes


def shares(tree, all_axes):
    """Where a fork and two of its ways show rings of 8 cm or more: the ways'
    cross-section over the parent's, and the thinner way over the thicker."""
    lines = {}
    for a in all_axes:
        s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(tree.at[a], axis=0), axis=1))]
        for k, n in enumerate(a[1:], 1):
            lines[n] = (a, s, k)
    out = []
    for a in all_axes[1:]:
        fork = a[0]
        if fork not in lines:
            continue
        s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(tree.at[a], axis=0), axis=1))]
        if s[-1] < LIMB:
            continue
        host, host_s, k = lines[fork]
        before = thickness(tree, host, host_s[k] - 0.8, host_s[k] - 0.2, host_s)
        if not before >= FLOOR:
            continue
        after = thickness(tree, host, host_s[k] + 0.3, host_s[k] + 0.9, host_s)
        side = thickness(tree, a, 0.4, 1.3, s)
        if after >= FLOOR and side >= FLOOR:
            out.append(((after**2 + side**2) / before**2, min(after, side) / max(after, side)))
    return out


def cells(at):
    """The wood in cells of 20 cm, each once."""
    return (np.unique(np.floor(at / 0.2).astype(int), axis=0) + 0.5) * 0.2


def crown(wood, foot, top):
    """The crown's half width in ten bands of the tree's height, and the
    largest jut of a bough in twenty bands of the crown's."""
    low = foot * top
    middle = wood[wood[:, 2] >= low][:, :2].mean(0)
    off = wood[:, :2] - middle
    far, way = np.hypot(*off.T), np.arctan2(off[:, 1], off[:, 0])
    side = (np.floor((way + np.pi) / (2 * np.pi) * 12).astype(int)) % 12

    def spread(inside):
        each = [
            np.quantile(far[inside & (side == k)], 0.98) if (inside & (side == k)).any() else 0
            for k in range(12)
        ]
        return float(np.median(each))

    band = np.minimum((wood[:, 2] / top * 10).astype(int), 9)
    width = [spread((band == k) & (wood[:, 2] >= low)) / top for k in range(10)]
    part = np.floor((wood[:, 2] - low) / (top - low) * 20).astype(int).clip(-1, 19)
    radius = max(spread(part == k) for k in range(20))
    jut = 0.0
    for turn in np.arange(16) * np.pi / 8:
        seen = off @ [np.cos(turn), np.sin(turn)]
        reach = np.array(
            [np.quantile(seen[part == k], 0.98) if (part == k).any() else np.nan for k in range(20)]
        )
        for k in range(1, 19):
            down, up = reach[max(k - 4, 0) : k], reach[k + 1 : k + 5]
            if reach[k] == reach[k] and np.isfinite(down).any() and np.isfinite(up).any():
                jut = max(jut, min(reach[k] - np.nanmin(down), reach[k] - np.nanmin(up)) / radius)
    return width, jut


def read(tree, wood):
    """Every figure of a tree as a list of values. `wood` is where its wood
    stands, for the crown's outline."""
    top = tree.at[:, 2].max()
    trunk, trunk_s, held, all_axes = limbs(tree, top)
    height = tree.at[trunk, 2]
    at_height = lambda z: float(np.interp(z, np.maximum.accumulate(height), trunk_s))
    girth = lambda z: thickness(tree, trunk, at_height(z) - 0.45, at_height(z) + 0.45, trunk_s)
    breast = girth(1.3)
    taper = [girth(t * top) if t * top < height.max() else np.nan for t in TENTHS]
    taper = [d / breast if d >= FLOOR else np.nan for d in taper]
    foot = min((l["foot"] for l in held), default=1.0)
    width, jut = crown(cells(wood), foot, top)
    span = lambda l: (l["foot"] - foot) / max(1 - foot, 1e-6)
    gaps = []
    for low in np.arange(foot * top, top, 2.0):
        ways = np.sort([l["way"] for l in held if low <= l["foot"] * top < low + 2])
        if len(ways) >= 3:
            gaps += list(np.diff(np.r_[ways, ways[0] + 360]) * len(ways) / 360)
    thick = [l for l in held if l["thick"] >= FLOOR and l["under"] == l["under"]]
    forks = shares(tree, all_axes)
    out = {
        "lowest limb": [foot],
        "limbs a metre of crown": [len(held) / max((1 - foot) * top, 1e-6)],
        "angle at the trunk": [l["near"] for l in held],
        "angle, middle third": [l["middle"] for l in held],
        "angle, last third": [l["outer"] for l in held],
        "gap around the trunk over even": gaps,
        "ways' section over parent's": [f[0] for f in forks],
        "thinner way over thicker": [f[1] for f in forks],
        "side branches a metre of limb": [l["sides"] for l in held],
        "winding": [l["winding"] for l in held],
        "turning deg/m": [l["turning"] for l in held],
        "reach of a lone bough": [jut],
    }
    for name, lo, hi in (("low", 0, 1 / 3), ("middle", 1 / 3, 2 / 3), ("high", 2 / 3, 1.01)):
        out[f"limb length, {name} crown"] = [l["length"] for l in held if lo <= span(l) < hi]
        out[f"limb over trunk, {name} crown"] = [l["thick"] / l["under"] for l in thick if lo <= span(l) < hi]
    for t, d in zip(TENTHS, taper):
        out[f"trunk at {t:.1f}"] = [d] if d == d else []
    for k, w in enumerate(width):
        out[f"crown half width {k / 10:.1f}-{(k + 1) / 10:.1f}"] = [w]
    kept = [{k: (v if k != "nodes" else [int(v[0]), int(v[-1])]) for k, v in l.items()} for l in held]
    for l in kept:
        l["foot_at"], l["tip_at"] = (tree.at[n].tolist() for n in l["nodes"])
        del l["nodes"]
    meta = {"height": top, "breast": breast, "jut": jut, "lost": tree.lost, "limbs": kept}
    return {"figures": out, "tree": meta}
