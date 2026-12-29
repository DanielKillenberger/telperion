"""From points to limbs, for a scanned tree and a grown one alike: the points
become one line of nodes a limb, and a stretch of limb gets a thickness only
where its points show a ring of bark. Metres, z up."""

import numpy as np
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components, dijkstra
from scipy.spatial import cKDTree

CELL = 0.025
STEP = 0.12
BRIDGES = (0.15, 0.3, 0.6, 1.0)


def thinned(p, cell):
    """One point a cell, the mean of those in it, and each point's cell."""
    key = np.floor((p - p.min(0)) / cell).astype(np.int64)
    key = key[:, 0] + key[:, 1] * 100_000 + key[:, 2] * 10_000_000_000
    _, of, n = np.unique(key, return_inverse=True, return_counts=True)
    mean = np.stack([np.bincount(of, p[:, k]) for k in range(3)], 1) / n[:, None]
    return mean, of


def graph(v):
    """Neighbouring cells joined, and islands bridged to the nearest wood."""
    d, j = cKDTree(v).query(v, k=11, distance_upper_bound=0.09)
    i = np.repeat(np.arange(len(v)), 10)
    d, j = d[:, 1:].ravel(), j[:, 1:].ravel()
    real = np.isfinite(d)
    rows, cols, far = [i[real]], [j[real]], [d[real]]
    joined = lambda: coo_matrix(
        (np.concatenate(far), (np.concatenate(rows), np.concatenate(cols))), (len(v),) * 2
    ).tocsr()
    for reach in BRIDGES:
        for _ in range(6):
            _, part = connected_components(joined(), directed=False)
            foot = v[:, 2] < v[:, 2].min() + 1
            main = np.bincount(part[foot]).argmax()
            out = np.flatnonzero(part != main)
            if not len(out):
                break
            held = np.flatnonzero(part == main)
            d, j = cKDTree(v[held]).query(v[out], distance_upper_bound=reach)
            by = np.lexsort((d, part[out]))
            first = by[np.r_[True, np.diff(part[out][by]) != 0]]
            first = first[np.isfinite(d[first])]
            if not len(first):
                break
            rows.append(out[first])
            cols.append(held[j[first]])
            far.append(d[first])
    return joined()


class Traced:
    """Nodes, each node's parent (always earlier), and the points of each."""

    def __init__(self, p):
        p = p - [0, 0, p[:, 2].min()]
        v, of = thinned(p, CELL)
        g = graph(v)
        foot = np.flatnonzero(v[:, 2] < 0.3)
        far, before, _ = dijkstra(g, directed=False, indices=foot, min_only=True, return_predecessors=True)
        kept = np.isfinite(far)
        self.lost = 1 - kept.mean()
        level = np.where(kept, far / STEP, -1).astype(int)
        e = g.tocoo()
        same = (level[e.row] == level[e.col]) & kept[e.row]
        _, node = connected_components(
            coo_matrix((np.ones(same.sum()), (e.row[same], e.col[same])), g.shape), directed=False
        )
        # Nodes in the order of their distance, so that a parent comes first.
        first = np.lexsort((far, node))
        first = first[np.r_[True, np.diff(node[first]) != 0]]
        first = first[kept[first]]
        first = first[np.lexsort((far[first], level[first]))]
        rank = np.full(node.max() + 1, -1)
        rank[node[first]] = np.arange(len(first))
        node = np.where(kept, rank[node], -1)
        back = before[first]
        self.parent = np.where(back >= 0, node[back], -1)
        # The feet are one: every later one hangs on the largest.
        roots = np.flatnonzero(self.parent < 0)
        trunk = roots[np.argmax(np.bincount(node[kept], minlength=len(first))[roots])]
        order = np.r_[trunk, np.delete(np.arange(len(first)), trunk)]
        place = np.argsort(order)
        self.parent = np.where(self.parent[order] >= 0, place[self.parent[order]], 0)
        self.parent[0] = -1
        node = np.where(node >= 0, place[node], -1)
        n = np.maximum(np.bincount(node[kept], minlength=len(first)), 1)
        self.at = (
            np.stack([np.bincount(node[kept], v[kept, k], len(first)) for k in range(3)], 1) / n[:, None]
        )
        own = node[of]
        by = np.argsort(own, kind="stable")
        self.points, self.start = p[by], np.searchsorted(own[by], np.arange(len(first) + 1))

    def across(self, nodes):
        """The limb's thickness over these nodes where a ring is seen, else nan."""
        a = self.at[nodes]
        line = a[-1] - a[0]
        if len(nodes) < 2 or not np.linalg.norm(line) > 0.05:
            return np.nan
        p = np.concatenate([self.points[self.start[n] : self.start[n + 1]] for n in nodes])
        return 2 * ring(p - a.mean(0), line / np.linalg.norm(line))


def ring(p, axis):
    """The radius of the hollow circle the points lie on: points on 7 of 12
    sides, six in ten of those near it on it, and few inside. Else nan."""
    if len(p) < 20:
        return np.nan
    u = np.cross(axis, [1, 0, 0] if abs(axis[0]) < 0.8 else [0, 1, 0])
    u /= np.linalg.norm(u)
    q = np.c_[p @ u, p @ np.cross(axis, u)]
    middle = np.median(q, 0)
    size = np.median(np.hypot(*(q - middle).T))
    best, most = np.nan, 0.6
    for guess in (size, 0.6 * size, 0.35 * size):
        c, r = middle, guess
        for _ in range(12):
            far = np.hypot(*(q - c).T)
            near = np.abs(far - r) < max(0.4 * r, 0.015)
            if near.sum() < 15:
                break
            x, y = q[near].T
            s = np.linalg.lstsq(np.c_[2 * x, 2 * y, np.ones(len(x))], x * x + y * y, rcond=None)[0]
            square = s[2] + s[0] ** 2 + s[1] ** 2
            if square <= 0:
                break
            c, r = s[:2], np.sqrt(square)
        far = np.hypot(*(q - c).T)
        close = np.count_nonzero(far < 1.4 * r)
        if close < 20 or not 0.01 < r < 1:
            continue
        on = np.abs(far - r) < max(0.15 * r, 0.01)
        sides = np.histogram(np.arctan2(*(q[on] - c).T[::-1]), 12, (-np.pi, np.pi))[0]
        inside = np.count_nonzero(far < 0.6 * r) / close * (1.96 / 0.36)
        share = on.sum() / close
        if share >= most and (sides >= 2).sum() >= 7 and inside < 0.25:
            best, most = r, share
    return best


class Grown:
    """A grown tree's own nodes and radii, in the same shape: what is true of it."""

    def __init__(self, path):
        d = np.fromfile(path, "<f4").reshape(-1, 6).astype(float)
        self.parent = d[:, 0].astype(int)
        self.at = d[:, [1, 3, 2]]
        self.r0, self.r1 = d[:, 4], d[:, 5]
        self.lost = 0.0

    def across(self, nodes):
        return 2 * np.median(self.r1[nodes])

    def wood(self, thinnest=0.005):
        """Places along the wood, ten centimetres apart or closer."""
        i = np.flatnonzero((self.parent >= 0) & (2 * self.r1 >= thinnest))
        a, b = self.at[self.parent[i]], self.at[i]
        n = np.ceil(np.linalg.norm(b - a, axis=1) / 0.1).astype(int) + 1
        k = np.repeat(np.arange(len(i)), n)
        t = (np.arange(n.sum()) - np.repeat(np.cumsum(n) - n, n)) / n[k]
        return a[k] + (b - a)[k] * t[:, None]

    def points(self, seed, thinnest=0.005, shadow=0.0):
        """The tree as a scanner would leave it: its bark with 6 mm of noise on
        a 15 mm grid. `shadow` is the share of 20 cm cells lost above half
        the height; wood thinner than `thinnest` across is not seen."""
        rng = np.random.default_rng(seed)
        i = np.flatnonzero((self.parent >= 0) & (2 * self.r1 >= thinnest))
        a, b = self.at[self.parent[i]], self.at[i]
        run = b - a
        length = np.linalg.norm(run, axis=1)
        size = np.maximum(self.r1[i], 0.002)
        n = rng.poisson(2 * np.pi * size * length / 0.009**2)
        k = np.repeat(np.arange(len(i)), n)
        t = rng.random(len(k))
        axis = run / np.maximum(length, 1e-9)[:, None]
        side = np.where(np.abs(axis[:, :1]) < 0.8, [[1.0, 0, 0]], [[0, 1.0, 0]])
        u = np.cross(axis, side)
        u /= np.linalg.norm(u, axis=1)[:, None]
        w = np.cross(axis, u)
        turn = rng.uniform(0, 2 * np.pi, len(k))[:, None]
        r = (self.r0[i][k] * (1 - t) + self.r1[i][k] * t)[:, None]
        p = a[k] + run[k] * t[:, None] + r * (np.cos(turn) * u[k] + np.sin(turn) * w[k])
        p += rng.normal(0, 0.006, p.shape)
        if shadow:
            cell = np.floor(p / 0.2).astype(np.int64) @ [73856093, 19349663, 83492791]
            lost = np.random.default_rng(seed + 1).random(9973)[np.abs(cell) % 9973] < shadow
            p = p[~(lost & (p[:, 2] > p[:, 2].max() / 2))]
        key = np.floor(p / 0.015).astype(np.int64)
        key = key @ [1, 100_000, 10_000_000_000]
        return p[np.unique(key, return_index=True)[1]]
