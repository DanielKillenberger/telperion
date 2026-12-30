"""The page's picture and its last figures: six seeds of the arms that matter, Fleck's trees beside them."""
import os, sys, collections
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from thin_kit import *
import matplotlib
matplotlib.use('Agg')
import matplotlib.pyplot as plt

O = os.environ['OUT'] + '/'
MORE = dict(SIDE=.5, MORE=4)
ARMS = [('as shipped', 'today', {}), ('new values', 'new', {}), ('new values, side shoots x4, half as long', 'new', MORE)]


def run(j):
    n, w, e, s = j
    S, L, ar, yr = grow(rows(w, 1), s, 100, {}, e)
    c = crown(L, ar[0])
    ln = np.linalg.norm(S[:, 5:8] - S[:, 2:5], axis=1); new = (S[:, 0] > 0) & (S[:, 17] == 100); o = S[:, 9] > 0
    par = S[:, 1].astype(int); par = np.where(par < 0, 0, par)
    side = new & o & (S[:, 9] > S[par, 9])  # born this year from a bud, not the tip's own growth
    on = new & o & ~side
    alive = S[:, 0] > 0
    c.update(top=100 * ln[new & ~o].max(initial=0), side=100 * np.median(ln[side]) if side.any() else 0, on=100 * np.median(ln[on]) if on.any() else 0,
             nside=side.sum() / max(ln[on].sum(), 1e-6), per=ln[new].sum(), nlong=np.mean(ln[new & o] > .1), dbh=100 * S[(S[:, 9] == 0) & alive & (S[:, 4] <= 1.3) & (S[:, 7] >= 1.3), 8].max(initial=0))
    return n, s, c, L, ar[0]


R = many(run, [(*a, s) for a in ARMS for s in range(41, 47)], 6)
G = collections.defaultdict(list)
for r in R: G[r[0]].append(r)
for k, v in G.items():
    print(k)
    for q in ('h', 'dbh', 'leaf', 'ground', 'tlai', 'dens', 'topd', 'lo', 'mid', 'top', 'side', 'on', 'nside', 'nlong'):
        x = [r[2][q] for r in v]; print(f'   {q:6s} {np.median(x):8.2f}   {min(x):8.2f} to {max(x):8.2f}')

INK, MUTE, GREEN = '#25211d', '#6d665e', '#3f7d3a'
plt.rcParams.update({'font.size': 15, 'font.family': 'sans-serif', 'text.color': INK, 'axes.edgecolor': MUTE})
rng = np.random.default_rng(1)
fig, ax = plt.subplots(1, 3, figsize=(17, 11), sharey=True, facecolor='#f6f4ef')
for a, (k, _, _) in zip(ax, ARMS):
    v = sorted(G[k], key=lambda r: r[2]['tlai']); r = v[len(v) // 2]; L = r[3]; c = r[2]
    m = np.abs(L[:, 2] - np.average(L[:, 2], weights=L[:, 3])) < 1.   # a slice 2 m thick through the crown
    n = int(L[m, 3].sum() / L[:, 3].sum() * r[4] * 120)               # 120 dots to a square metre of leaf in every picture
    i = rng.choice(np.where(m)[0], n, p=L[m, 3] / L[m, 3].sum()); q = L[i][:, [0, 1]] + rng.normal(0, .05, (n, 2))
    a.scatter(q[:, 0], q[:, 1], s=1.6, c=GREEN, alpha=.55, lw=0)
    a.set_facecolor('#f6f4ef'); a.set_aspect('equal'); a.set_xlim(-12.5, 12.5); a.set_ylim(0, 39)
    a.set_title(f"{k}\nleaf over ground {c['tlai']:.1f}   ·   {c['dens']:.2f} m² per m³", fontsize=16)
    for s in ('top', 'right'): a.spines[s].set_visible(False)
    a.tick_params(colors=MUTE)
ax[0].set_ylabel('metres')
fig.tight_layout(); fig.savefig(O + 'l-slice.jpg', dpi=110, pil_kwargs=dict(quality=88))

# layers from the top down: real layer densities run .1 to 2.4 and are highest at the top
fig, ax = plt.subplots(figsize=(10, 6.5), facecolor='#f6f4ef'); ax.set_facecolor('#f6f4ef')
COL = ('#8a8178', '#c2671f', GREEN)
for (k, _, _), col in zip(ARMS, COL):
    u = np.linspace(.5, 12.5, 13); ys = []
    for r in G[k]:
        l = r[2]['lay']; d = l[:, 1] / np.maximum(l[:, 2], 1); ys.append(np.interp(u, (l[-1, 0] - l[:, 0])[::-1] + .5, d[::-1], right=np.nan))
    y = np.nanmedian(ys, axis=0); ax.plot(y, u, color=col, lw=3, label=k)
ax.axvspan(.76, 1.05, color='#2a6f97', alpha=.16, lw=0, label='mean of a real crown, two forest beeches')
ax.invert_yaxis(); ax.set_xlim(0, 2); ax.set_xlabel('leaf, m² in a cubic metre of crown'); ax.set_ylabel('metres below the top')
ax.legend(frameon=False, loc='lower right', fontsize=13)
for s in ('top', 'right'): ax.spines[s].set_visible(False)
fig.tight_layout(); fig.savefig(O + 'l-layers.jpg', dpi=110, pil_kwargs=dict(quality=88))
