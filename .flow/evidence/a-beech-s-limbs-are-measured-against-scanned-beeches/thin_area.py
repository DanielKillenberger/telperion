import os, sys, collections
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from thin_kit import *

jobs = [(w, f, a, s) for w in SETS for f in (1, 0) for a in (40, 100) for s in range(41, 47)]


def run(j):
    w, f, a, s = j
    S, L, ar, yr = grow(rows(w, f), s, a)
    return j, crown(L, ar[0]), yr[-1]


G = collections.defaultdict(list)
for j, c, y in many(run, jobs): G[j[:3]].append(c)
K = ('h', 'leaf', 'ground', 'tlai', 'vol', 'dens', 'maxd', 'topd', 'lo', 'mid')
print('set forest age |', *K)
for k, v in G.items(): print(*k, '|', *(f"{np.median([c[x] for c in v]):.2f}" for x in K))
