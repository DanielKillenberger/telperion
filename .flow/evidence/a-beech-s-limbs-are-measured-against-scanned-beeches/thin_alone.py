"""Each suspect alone: what leaf it brings and how densely it stands."""
import os, sys, collections
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from thin_kit import *

ARMS = {
    'as it is': {},
    'light: leaves let more through (k .51 to .30)': dict(wood=dict(extinctionK=.30)),
    'upkeep: leaf as heavy as its light, sourced': dict(env=dict(SHADE=1)),
    'upkeep: leaf breathing off': dict(wood=dict(leafDarkRespRate=0.)),
    'life: every shoot renewed whatever it earns': dict(env=dict(RENEW=1)),
    'life: no limb shed for debt': dict(env=dict(NODEBT=1)),
    'life: leaves on wood of any thickness': dict(env=dict(DBARK=9)),
    'buds: every leafy shoot with room opens': dict(env=dict(OPEN=1)),
    'room: twice the shoots a metre': dict(env=dict(SPRAY=9.2)),
    'leaf: twice the leaf a shoot': dict(form=dict(fineShootLeafM2=.018)),
    'money: pMax up by half': dict(wood=dict(pMax=1.5)),
    'money: twice the leaf on a pipe': dict(wood=dict(leafPerSapwoodLo=2., leafPerSapwoodHi=2.)),
    'side axes: ageing step at a fork off': dict(form=dict(paStepBranch=0.)),
    'side axes: no yearly ageing': dict(form=dict(paAgingRate=0.)),
    'side axes: leader holds none back': dict(form=dict(apicalControl=.05)),
    'side axes: readiness 1.5x': dict(form=dict(branchReadiness=1.5)),
}
CASES = [('new', 1, 100), ('today', 1, 40), ('new', 1, 40)]
SEEDS = (41, 42, 43)
BASE = {"pMax":0.45,"leafPerSapwoodLo":0.331,"leafPerSapwoodHi":0.331,"branchReadiness":4.45}
MULT = {'pMax', 'leafPerSapwoodLo', 'leafPerSapwoodHi', 'branchReadiness'}


def run(j):
    name, (w, f, a), s = j; arm = ARMS[name]; form = rows(w, f); wood = {}
    for k, v in arm.get('form', {}).items(): form[k] = v * form.get(k, BASE[k]) if k in MULT else v
    for k, v in arm.get('wood', {}).items(): wood[k] = v * BASE[k] if k in MULT else v
    try: S, L, ar, yr = grow(form, s, a, wood, arm.get('env', {}))
    except RuntimeError as e: return j, None, str(e)
    al = S[S[:, 0] > 0]; ln = np.linalg.norm(al[:, 5:8] - al[:, 2:5], axis=1)
    return j, crown(L, ar[0]), (ln.sum(), al[:, 12].sum() / al[:, 13].sum())


if __name__ == '__main__':
    pick = CASES[int(sys.argv[1])]
    G = collections.defaultdict(list)
    for j, c, x in many(run, [(n, pick, s) for n in ARMS for s in SEEDS], 3):
        if c is None: print(j, x)
        else: G[j[0]].append((c, x))
    print(*pick, '| leaf m2, ground m2, leaf over ground, a m3 of crown, height, limb wood m, room filled')
    for k, v in G.items():
        q = lambda n: np.median([c[n] for c, _ in v])
        print(f"{k:50s} {q('leaf'):6.0f} {q('ground'):5.0f} {q('tlai'):5.2f} {q('dens'):5.2f} {q('h'):5.1f} {np.median([x[0] for _, x in v]):6.0f} {np.median([x[1] for _, x in v]):.2f}")
