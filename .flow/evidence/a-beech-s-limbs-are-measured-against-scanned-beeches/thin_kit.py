import json, os, subprocess, tempfile
import numpy as np
from concurrent.futures import ThreadPoolExecutor
from scipy.spatial import ConvexHull

B = os.environ['EXAMPLES'] + '/'  # target/ci/examples of a build with thin-crown-trial.diff
E = os.path.dirname(os.path.abspath(__file__)) + '/'
dome = json.load(open(E + 'dome-beech.json'))
low = {**dome, 'shootOrthotropy': 0., 'lateralAngleTarget': .7, 'phototropism': .3, 'shootMaxM': .8}
SETS = {'today': {}, 'new': low}


def rows(who, forest):
    r = {**SETS[who], 'neighbourCloseness': .968 if forest else 0.}
    if who == 'new' and forest: r['neighbourHeight'] = .6
    return r


def grow(form, seed, age, wood={}, env={}, preset='european-beech', place=True):
    with tempfile.TemporaryDirectory() as d:
        j = d + '/r.json'
        json.dump({'traits': {'form': form, 'wood': wood}}, open(j, 'w'))
        e = {**os.environ, **{k: str(v) for k, v in env.items()}, 'LEAF_BOOK': d + '/b', 'LEAF_YEARS': str(age)}
        cmd = [B + 'leaf_place', j, str(seed), str(age), d + '/l.f32', preset] if place else [B + 'beech_wood', preset, j, str(seed), str(age)]
        o = subprocess.run(cmd, env=e, capture_output=True, text=True)
        if o.returncode: raise RuntimeError(o.stderr[-400:])
        S = np.fromfile(d + f'/b-{age}.f32', '<f4').reshape(-1, 20).astype(float)
        L = np.fromfile(d + '/l.f32', '<f4').reshape(-1, 4).astype(float) if place else None
    out = o.stdout.splitlines()
    yr = [[float(x) for x in l.split()[1::2]] for l in out if l.startswith('year')]
    return S, L, ([float(x) for x in out[-1].split()[1::2]] if place else None), yr


def hull(p):
    return ConvexHull(p).volume if len(p) > 3 else 0.


def crown(L, area):
    """The leaf read as Fleck reads it: convex outline, layers of 1 m."""
    P = L[:, [0, 2]]; y = L[:, 1]; w = L[:, 3] / L[:, 3].sum() * area
    c = np.average(P, axis=0, weights=w); r = np.hypot(*(P - c).T)
    keep = r <= np.quantile(r, .99)
    g = hull(P[keep]); lay = []; vol = 0
    for z in np.arange(np.floor(y.min()), y.max(), 1.):
        m = (y >= z) & (y < z + 1) & keep
        if m.sum() < 8: continue
        v = hull(P[m]); vol += v; lay.append((z, w[m].sum(), v))
    lay = np.array(lay); D = lay[:, 1] / np.maximum(lay[:, 2], 1.)
    q = np.quantile(y, [.05, .5, .95])
    return dict(leaf=area, ground=g, tlai=area / g, vol=vol, dens=area / vol, maxd=D.max(), topd=D[-3:].mean(),
                h=y.max(), lo=q[0] / y.max(), mid=q[1] / y.max(), lay=lay)


def many(f, jobs, n=8):
    return list(ThreadPoolExecutor(n).map(f, jobs))
