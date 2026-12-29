"""Side branches: how many, how long, how the crown answers. Beech arms, or other species as shipped."""
import os, sys, collections
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from thin_kit import *

LAW = {
    'as it is': {},
    'readiness x2': dict(x=dict(branchReadiness=2)),
    'readiness x4': dict(x=dict(branchReadiness=4)),
    'fork ageing step .28 to .1': dict(form=dict(paStepBranch=.1)),
    'longest shoot x.5': dict(x=dict(shootMaxM=.5)),
    'shoot x.5, readiness x4': dict(x=dict(shootMaxM=.5, branchReadiness=4)),
    'shoot x.5, readiness x4, step .1': dict(form=dict(paStepBranch=.1), x=dict(shootMaxM=.5, branchReadiness=4)),
    'the same, a third of the leaf a metre': dict(form=dict(paStepBranch=.1), x=dict(shootMaxM=.5, branchReadiness=4), env=dict(SPRAY=1.5)),
    'only a third of the leaf a metre': dict(env=dict(SPRAY=1.5)),
}
COMMON = {
    'as it is': {},
    'k x.6': dict(wx=dict(extinctionK=.6)),
    'leaf breathing off': dict(wood=dict(leafDarkRespRate=0.)),
    'no limb shed': dict(env=dict(NODEBT=1)),
    'readiness x2': dict(x=dict(branchReadiness=2)),
    'longest shoot x.5': dict(x=dict(shootMaxM=.5)),
}
BOTH = {
    'as it is': {},
    'wood as tall as today': dict(form=dict(neighbourHeight=.5)),
    'side shoots half as long': dict(env=dict(SIDE=.5)),
    'x2 side shoots': dict(env=dict(MORE=2)),
    'x4 side shoots': dict(env=dict(MORE=4)),
    'x4 side shoots, half as long': dict(env=dict(SIDE=.5, MORE=4)),
    'x4 side shoots, a quarter as long': dict(env=dict(SIDE=.25, MORE=4)),
    'x8 side shoots, a quarter as long': dict(env=dict(SIDE=.25, MORE=8)),
}
ROWS = {
    'readiness x4, step .28 to .45': dict(form=dict(paStepBranch=.45), x=dict(branchReadiness=4)),
    'readiness x4, step .28 to .6': dict(form=dict(paStepBranch=.6), x=dict(branchReadiness=4)),
    'readiness x4, leader holds .4': dict(form=dict(apicalControl=.4), x=dict(branchReadiness=4)),
    'readiness x4, leader holds .8': dict(form=dict(apicalControl=.8), x=dict(branchReadiness=4)),
}
KIND = {k: BOTH[k] for k in ('as it is', 'side shoots half as long', 'x4 side shoots', 'x4 side shoots, half as long')}
WHERE = {'both': [('new', 1, 100)], 'both40': [('today', 1, 40), ('new', 1, 40)], 'alone': [('new', 0, 40)]}
# PRESETS: a file of {preset id: family.traits}, from the generated catalogue
P = json.load(open(os.environ['PRESETS']))


def run(j):
    name, arm, who, forest, age, s = j
    form = rows(who, forest) if who in SETS else {}
    own = P['european-beech' if who in SETS else who]; wood = dict(arm.get('wood', {}))
    form.update(arm.get('form', {}))
    for k, v in arm.get('x', {}).items(): form[k] = v * form.get(k, own['form'][k])
    for k, v in arm.get('wx', {}).items(): wood[k] = v * own['wood'][k]
    try: S, L, ar, yr = grow(form, s, age, wood, arm.get('env', {}), 'european-beech' if who in SETS else who)
    except RuntimeError as e: return j, None, str(e)[:200]
    c = crown(L, ar[0]); al = S[:, 0] > 0; ln = np.linalg.norm(S[:, 5:8] - S[:, 2:5], axis=1); par = S[:, 1].astype(int)
    first = {}
    for i in range(len(S)):
        p = par[i]
        if al[i] and p >= 0 and S[i, 9] == S[p, 9]: first.setdefault(p, i)
    axis = np.arange(len(S)); L0 = np.zeros(len(S)); lf = np.zeros(len(S))
    for i in range(len(S)):
        if not al[i]: continue
        p = par[i]
        if p >= 0 and first.get(p) == i: axis[i] = axis[p]
        L0[axis[i]] += ln[i]; lf[axis[i]] += S[i, 11]
    n = ((L0 > .3) & (lf > 0)).sum(); tips = (al & (S[:, 19] > 0)).sum()
    m = al & (S[:, 12] > 0)
    new = al & (S[:, 17] == age)
    c.update(axes=n, axm3=n / c['vol'], tips=tips, wood=ln[al].sum(), room=S[al, 12].sum() / max(S[al, 13].sum(), 1), light=np.average(S[m, 14], weights=S[m, 11]),
             perm=np.average(S[m, 11] / ln[m], weights=ln[m]), shoot=100 * np.median(ln[new]) if new.any() else 0, unused=100 * yr[-1][4] / yr[-1][2])
    return j, c, ''


K = ('h', 'leaf', 'ground', 'tlai', 'dens', 'topd', 'axes', 'axm3', 'tips', 'shoot', 'wood', 'room', 'light', 'perm', 'unused')


def show(jobs, n):
    G = collections.defaultdict(list)
    for j, c, e in many(run, jobs, n):
        if c is None: print(j[0], j[2:], e)
        else: G[(*j[2:5], j[0])].append(c)
    print(' ' * 62, *(f'{k:>6s}' for k in K))
    for k, v in G.items(): print(f"{' '.join(map(str, k)):62s}", *(f"{np.median([c[x] for c in v]):6.{0 if x in ('leaf', 'ground', 'axes', 'tips', 'wood') else 2}f}" for x in K))


if __name__ == '__main__':
    w = sys.argv[1]
    if w == 'law': show([(n, a, 'new', 1, 100, s) for n, a in LAW.items() for s in (41, 42, 43)], 4)
    elif w == 'rows': show([(n, a, 'new', 1, 100, s) for n, a in ROWS.items() for s in (41, 42, 43)], 4)
    elif w == 'lone': show([(n, a, who, 0, y, s) for who, y in (('today', 40), ('new', 40), ('today', 100)) for n, a in KIND.items() for s in (41, 42, 43)], 3)
    elif w == 'kind': show([(n, a, w2, '-', 40, s) for w2 in sys.argv[2:] for n, a in KIND.items() for s in (41, 42, 43)], 2)
    elif w in WHERE: show([(n, a, who, f, y, s) for who, f, y in WHERE[w] for n, a in BOTH.items() for s in (41, 42, 43)], 4)
    elif w == 'law40': show([(n, a, 'today', 1, 40, s) for n, a in LAW.items() for s in (41, 42, 43)], 4)
    else: show([(n, a, w2, '-', 40, s) for w2 in sys.argv[2:] for n, a in COMMON.items() for s in (41, 42, 43)], 4)
