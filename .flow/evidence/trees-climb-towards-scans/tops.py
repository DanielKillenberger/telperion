"""Ten seeds a set of rows: wood, thin share, leaves, and into how many separate stems the top parts.

  tops.py <species> <name>=<rows.json>...   run with `python -I`"""
import json, os, subprocess, sys
D = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, D)
import climb as C
import numpy as np
from scipy.ndimage import label
LEAF = C.GROW.replace('beech_wood', 'leaf_drawn')

def stems(p):
    """In each metre between 60 and 95 % of the height: clumps in plan holding a tenth of the metre's cells."""
    top = p[:, 2].max(); out = []
    for z in np.arange(.6 * top, .95 * top - 1, 1):
        q = p[(p[:, 2] >= z) & (p[:, 2] < z + 1), :2]
        if len(q) < 20: continue
        ij = np.floor((q - q.min(0)) / .25).astype(int)
        g = np.zeros(ij.max(0) + 1, bool); g[ij[:, 0], ij[:, 1]] = 1
        l, n = label(g, np.ones((3, 3))); size = np.bincount(l.ravel())[1:]
        out.append(int((size >= .1 * size.sum()).sum()))
    return np.array(out)

def say(o): return 'parted in two or more %.0f %%, in three or more %.0f %%' % (100 * (o >= 2).mean(), 100 * (o >= 3).mean())

if __name__ == '__main__':
    sp, *sets = sys.argv[1:]
    s = json.load(open(f'{D}/{sp}.json'))
    pts = {'start': {'rows': {}, 'ages': s['start_ages']}} | {n: json.load(open(f)) for n, f in (x.split('=') for x in sets)}
    for n, p in pts.items():
        for band, age in p['ages'].items():
            f = json.load(open(s['start'])); f['age'] = age; f['traits']['form'].update({**s['fixed'], **p['rows']})
            j = f'/var/tmp/climb/work/tops-{sp}.json'; km = []; thin = []; st = []
            for seed in range(11, 21):
                json.dump(f, open(j, 'w'))
                subprocess.run([C.GROW, 'ordinary', j, str(seed), str(age), '--out', '/var/tmp/climb/work/tops'], check=True, capture_output=True)
                q = f'/var/tmp/climb/work/tops-{seed}-{age}.f32'; t = C.Grown(q); os.remove(q)
                L = np.linalg.norm(t.at[1:] - t.at[t.parent[1:]], axis=1); d = 2000 * t.r1[1:]
                km.append(L.sum() / 1000); thin.append(L[d < 5].sum() / L.sum())
                if sp == 'poplar': st.append(stems(t.points(seed)))
            # Without --ages it would read the leaf at 60 years, whatever the file says.
            r = subprocess.run([LEAF, '--ages', str(age), '--threads', '2', '--seeds', '3', j], capture_output=True, text=True, check=True).stdout.strip().split('\n')[-3:]
            placed = np.mean([float(x.split('\t')[7]) for x in r]); tw = np.mean([float(x.split('\t')[8]) for x in r])
            print(f"{sp} {n} {band} age {age}: {np.mean(km):.1f} km, under 5 mm {100*np.mean(thin):.0f} %, placed {placed:.0f}, leafy twig {tw/1000:.1f} km, cm wood a leaf {1e5*np.mean(km)/placed:.1f}, cm leafy twig a leaf {100*tw/placed:.1f}", flush=True)
            for seed, o in zip(range(11, 21), st): print('   seed', seed, say(o))
    if sp == 'poplar':
        for b in s['bands']:
            B = C.Band(s, b)
            for t in B.fit + B.unseen:
                p = C.Y.ply(f"{s['ply']}/{t['id']}.ply"); p -= [0, 0, p[:, 2].min()]
                print('real', b['name'], t['id'], say(stems(p)))
