"""Along the limb: how much of the wood bears leaf, and what stops the rest."""
import os, sys, collections
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from thin_kit import *

jobs = [(w, f, a, s) for w, f, a in (('today', 1, 40), ('today', 1, 100), ('new', 1, 40), ('new', 1, 100), ('new', 0, 100)) for s in (41, 42, 43)]
A, PAR, D, ORD, PA, LEAF, SH, CAP, LI, P, C, BY, MAIN, TIP = 0, 1, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19


def run(j):
    w, f, a, s = j
    S, L, ar, yr = grow(rows(w, f), s, a)
    n = len(S); ln = np.linalg.norm(S[:, 5:8] - S[:, 2:5], axis=1)
    par = S[:, PAR].astype(int); alive = S[:, A] > 0; main = S[:, MAIN] > 0
    limb = np.full(n, -1); path = np.zeros(n)
    for i in range(n):
        if main[i] or par[i] < 0: continue
        p = par[i]
        if main[p]: limb[i] = i; path[i] = ln[i]
        else: limb[i] = limb[p]; path[i] = path[p] + ln[i]
    ok = alive & (limb >= 0)
    far = np.zeros(n)
    for i in np.where(ok)[0]: far[limb[i]] = max(far[limb[i]], path[i])
    big = ok & (far[np.maximum(limb, 0)] > 2.5)
    pos = (path - ln / 2) / np.maximum(far[np.maximum(limb, 0)], 1e-6)
    thin = 4.6 * ln / .02
    why = np.select([S[:, SH] > 0, S[:, CAP] < .1 * thin, S[:, P] < 0, S[:, P] <= S[:, C]], [0, 1, 2, 3], 4)
    T = np.zeros((5, 9))
    for b in range(5):
        m = big & (pos >= b / 5) & (pos <= (b + 1) / 5)
        tot = ln[m].sum()
        T[b] = [tot, S[m, LEAF].sum(), S[m, LEAF].sum() / tot, *(ln[m & (why == k)].sum() / tot for k in range(5)), np.average(S[m, LI], weights=ln[m])]
    # columns of leaf by distance from the trunk, over the crown's own radius
    y = L[:, 1]; cut = L[:, [0, 2]]; r = np.hypot(*cut.T); R = np.quantile(r, .95); wt = L[:, 3] / L[:, 3].sum() * ar[0]
    e = np.array([0, .17, .35, .5, .7, .9, 1.1]); col = [wt[(r >= R * u) & (r < R * v)].sum() / (np.pi * R * R * (v * v - u * u)) for u, v in zip(e, e[1:])]
    lim = S[ok | main]; full = lim[:, SH].sum() / max(lim[:, CAP].sum(), 1)
    m = alive & (S[:, SH] > 0)
    per = np.average(S[m, LEAF] / ln[m], weights=S[m, LEAF])
    return j, T, np.array(col), full, per, S[big, LEAF].sum() / S[alive, LEAF].sum(), np.average(S[m, LI], weights=S[m, LEAF])


G = collections.defaultdict(list)
for r in many(run, jobs): G[r[0][:3]].append(r)
print('fifth of limb from trunk: metres | leaf m2 | leaf a metre | bearing | too thick | newborn | light does not pay | room, pays, empty | light')
for k, v in G.items():
    T = np.mean([r[1] for r in v], axis=0)
    print('\n', *k, 'room filled %.2f' % np.mean([r[3] for r in v]), 'leaf a metre where leaf is %.2f' % np.mean([r[4] for r in v]), 'on limbs %.2f' % np.mean([r[5] for r in v]), 'mean light %.2f' % np.mean([r[6] for r in v]))
    for t in T: print('  %6.0f %6.0f %5.2f | %.2f %.2f %.2f %.2f %.2f | %.2f' % tuple(t))
    print('  leaf over ground from trunk to edge', np.round(np.mean([r[2] for r in v], axis=0), 1))
