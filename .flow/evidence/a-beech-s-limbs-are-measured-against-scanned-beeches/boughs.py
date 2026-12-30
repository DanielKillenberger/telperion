"""The boughs of a tree and how broad their sprays are: scans (skeletons) and grown trees by one method.
boughs.py scans [A,B..] | <seeds,> name=rows.json[+row=v]:<place>:<age> ...
A tree is nodes (x, y, z up) with a parent each. The way on from a node is the child with the most wood beyond it.
The trunk is that way from the foot; a bough is what leaves it above .3 of the height and is among the twelve with the most wood."""
import glob, json, os, subprocess, sys
import numpy as np
from concurrent.futures import ProcessPoolExecutor, as_completed
sys.path.insert(0, "/var/tmp/boughs")
D = "/var/tmp/beech-scans/drought/trees/"
NAMED = dict(A="2214_27", B="2219_24", C="2221_01", D="2215_03")
E = os.environ.get("ENGINE", "/var/tmp/boughs/leaf_place")
SHORT = .3   # side branches shorter than this are twigs a laser loses; dropped in both

def bald(P, par, r, thin):
    """The same tree without wood thinner than `thin` (radius, m): what a laser would keep."""
    k = (r >= thin) | (par < 0)
    for i, p in enumerate(par):
        if p >= 0 and not k[p]: k[i] = False
    at = np.cumsum(k) - 1; return P[k], np.where(par[k] >= 0, at[np.maximum(par[k], 0)], -1)

def tidy(P, par):
    n = len(par); ln = np.where(par >= 0, np.linalg.norm(P - P[np.maximum(par, 0)], axis=1), 0)
    wood = ln.copy(); far = np.zeros(n)
    for i in range(n - 1, -1, -1):
        p = par[i]
        if p >= 0: wood[p] += wood[i]; far[p] = max(far[p], far[i] + ln[i])
    kids = [[] for _ in range(n)]
    for i, p in enumerate(par):
        if p >= 0: kids[p].append(i)
    return ln, wood, far, kids

def way(i, wood, kids):
    o = [i]
    while kids[o[-1]]: o.append(max(kids[o[-1]], key=lambda c: wood[c]))
    return o

def under(i, kids):
    o = [i]; k = 0
    while k < len(o): o += kids[o[k]]; k += 1
    return np.array(o)

def spread(x, w, lo=.03, hi=.97):
    k = np.argsort(x); c = np.cumsum(w[k]) / w.sum(); return x[k][np.searchsorted(c, hi)] - x[k][np.searchsorted(c, lo)]

def boughs(P, par, most=12):
    ln, wood, far, kids = tidy(P, par); z = P[:, 2] - P[:, 2].min(); H = np.percentile(z, 99.99)
    foot = int(np.argmax(np.where(par < 0, wood, 0))); trunk = way(foot, wood, kids); on = set(trunk); B = []
    for t in trunk:
        for c in kids[t]:
            if c not in on and z[t] > .3 * H and far[c] + ln[c] > 1.5: B.append((wood[c], c, t))
    out = []
    for w, c, t in sorted(B, reverse=True)[:most]:
        axis = [t] + way(c, wood, kids); L = ln[axis[1:]].sum(); at = np.concatenate([[0], np.cumsum(ln[axis[1:]])])
        a = set(axis); side = [(at[k], far[x] + ln[x], x) for k, i in enumerate(axis[1:], 1) for x in kids[i] if x not in a and far[x] + ln[x] >= SHORT]
        u = under(c, kids); q = P[u] - P[t]; v = q[axis_in(u, axis)[-1]]; v = v / max(np.linalg.norm(v), 1e-6)
        s = np.cross([0, 0, 1.], v); s = s / max(np.linalg.norm(s), 1e-6); up = np.cross(v, s); al = q @ v; reach = np.percentile(al, 98)
        W, T = [], []
        for k in np.arange(0, 1, .1):                       # a window of a fifth of the bough, moved by a tenth
            m = (al >= k * reach) & (al < (k + .2) * reach)
            if ln[u][m].sum() > .5: W.append(spread(q[m] @ s, ln[u][m])); T.append(spread(q[m] @ up, ln[u][m]))
        side_l = np.sort([b for _, b, _ in side])[::-1]; strong = [a for a, b, _ in side if b >= .25 * L]
        from scipy.spatial import cKDTree
        m = u[1:] if u[0] == c else u; nn = np.maximum((ln[u] / .1).astype(int), 1); ii = np.repeat(np.arange(len(u)), nn); tt = (np.concatenate([np.arange(x) for x in nn]) + .5) / nn[ii]
        pts = P[par[u]][ii] + (P[u] - P[par[u]])[ii] * tt[:, None]; cells = np.unique(np.floor(pts / .25).astype(int), axis=0) * .25 + .125
        line = np.concatenate([P[a0] + (P[b0] - P[a0]) * x for a0, b0 in zip(axis[:-1], axis[1:]) for x in [np.linspace(0, 1, 5)[:, None]]]); near = cKDTree(line).query(cells)[0]
        out.append(dict(tight=(near < .1 * L).mean(), away=np.median(near) / L, cells=len(cells) / L ** 2, z=z[t] / H, L=L, Lh=L / H, width=max(W, default=0), ratio=max(W, default=0) / L, thick=max(T, default=0) / L,
                        first=min(strong) / L if strong else 1., longest=side_l[0] / L if len(side_l) else 0, three=side_l[:3].mean() / L if len(side_l) else 0,
                        strong=len(strong), dens=w / L))
    return out, fill(P, par, ln, H, P[trunk])

def axis_in(u, axis):
    at = {x: k for k, x in enumerate(u)}; return [at[x] for x in axis[1:]]

def fill(P, par, ln, H, T, cell=.5):
    """Share of the crown's hull that has wood within its half-metre cell, by layer of a tenth of the height."""
    from scipy.spatial import ConvexHull, Delaunay
    k = np.flatnonzero(par >= 0); n = np.maximum((ln[k] / .1).astype(int), 1); i = np.repeat(np.arange(len(k)), n)
    t = (np.concatenate([np.arange(m) for m in n]) + .5) / n[i]; q = P[par[k]][i] + (P[k] - P[par[k]])[i] * t[:, None]; q = q - [0, 0, P[:, 2].min()]; r = []; wide = []
    for a in np.arange(.4, 1, .1):
        s = q[(q[:, 2] >= a * H) & (q[:, 2] < (a + .1) * H)]
        if len(s) < 60: r.append(np.nan); wide.append(np.nan); continue
        d = np.linalg.norm(s[:, :2] - np.median(s[:, :2], 0), axis=1); s = s[d <= np.percentile(d, 98)]; c = np.unique(np.floor(s / cell).astype(int), axis=0)
        h = ConvexHull(s[:, :2]); r.append(len(c) * cell ** 3 / (h.volume * (s[:, 2].max() - s[:, 2].min()))); wide.append(2 * np.sqrt(h.volume / np.pi) / H)
    return r, wide

def scan(p):
    d = json.load(open(p)); d.pop("pc"); n = {int(a): b["pos"] for a, b in d["G_skel"]["nodes"]}; path = {int(float(k)): v for k, v in d["path_ids"].items()}
    ids = sorted((i for i in n if i in path), key=lambda i: len(path[i])); at = {i: j for j, i in enumerate(ids)}
    par = np.array([at.get(int(path[i][-2]), -1) if len(path[i]) > 1 else -1 for i in ids]); return boughs(np.array([n[i] for i in ids], float), par)

def grow(j):
    n, rows, seed, age = j; t = f"/var/tmp/boughs/g-{os.getpid()}"; json.dump({"traits": {"form": rows}}, open(t + ".json", "w"))
    o = subprocess.run([E, t + ".json", str(seed), str(age), t + ".l", "european-beech", t + ".w"], capture_output=True, text=True, timeout=150)
    if o.returncode: return None
    b = np.fromfile(t + ".w", "<f4").reshape(-1, 6).astype(float); P, par = b[:, [1, 3, 2]], b[:, 0].astype(int); B, F = boughs(*bald(P, par, b[:, 5], float(os.environ.get('THIN', '0'))))
    from prof import wood as W
    from ours import shape
    d = W(t + ".w", n); s = shape(d); R = s[1] * s[0]; h = b[:, 2]; k = np.flatnonzero((par >= 0) & (h >= 1.3) & (h[np.maximum(par, 0)] < 1.3))
    return B, F, [s[0], 2 * s[1], *s[2:8], 200 * b[k, 5].max(), float(o.stdout.split()[1]) / (np.pi * R * R)]

K = ["L", "Lh", "width", "ratio", "thick", "first", "longest", "three", "strong", "dens", "tight", "away", "cells"]
HEAD = f"{'':34} n | {'  '.join(k.rjust(5) for k in K)} | hull filled .4 to .9 | tall w/h .975 .925 .825 .725 .625 .525 dbh LAI"
def show(n, g):
    g = [x for x in g if x]
    if not g: return print(n, "none", flush=True)
    m = np.median([[np.median([b[k] for b in x[0]]) for k in K] for x in g], 0); f = np.nanmedian([x[1][0] for x in g], 0)
    e = np.nanmedian([x[2] for x in g], 0) if len(g[0]) > 2 else []
    print(f"{n:34}{len(g):2d} | " + "  ".join(f"{v:5.2f}" for v in m) + " | " + " ".join(f"{v:.2f}" for v in f) + " | " + " ".join(f"{v:.2f}" for v in e), flush=True)

if __name__ == "__main__":
    print(HEAD); N = int(os.environ.get("N", "7"))
    if sys.argv[1] == "scans":
        fs = {k: glob.glob(D + v + "*.json")[0] for k, v in NAMED.items()} if len(sys.argv) > 2 else {os.path.basename(p)[:7]: p for p in sorted(glob.glob(D + "*.json"))}
        with ProcessPoolExecutor(4) as ex: got = dict(zip(fs, ex.map(scan, fs.values())))
        for k, g in got.items(): show("scan " + k, [g])
        show("all scans", list(got.values()))
    else:
        from ours import PLACE
        seeds = [int(x) for x in sys.argv[1].split(",")]; todo = {}; J = {}
        with ProcessPoolExecutor(N) as ex:
            for a in sys.argv[2:]:
                n, r = a.split("=", 1); r, p, y = r.rsplit(":", 2); f, *m = r.split("+"); rows = json.load(open(f))["traits"]["form"] | {k: float(v) for k, v in (x.split("=") for x in m)} | PLACE[p]
                J[n] = [ex.submit(grow, (n, rows, s, int(y))) for s in seeds]
            for n, F in J.items(): show(n, [f.result() for f in F])
