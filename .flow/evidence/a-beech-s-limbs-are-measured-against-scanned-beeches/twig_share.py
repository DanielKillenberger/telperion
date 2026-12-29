"""Which of the shoots we measure were grown, and which drawn by the twig rule: a shoot counts as grown when its middle lies on a living segment of the grower's own books.
twig_share.py <rows.json> <closeness> <age> <seeds>     env NEAR: metres (.05); the books and the drawn tree mirror one axis"""
import json, os, subprocess, sys
import numpy as np
E = os.environ["EVIDENCE"]; sys.path[:0] = ["/var/tmp/beech-climb/s", E]
import beech as B
from lives import D
from trace import Grown
import figures as F
from scipy.spatial import cKDTree
# the plane and lime worker's axes (trees-climb-towards-scans/measure.py), so both shares are counted alike
figures = F
def long_axes(parent, at):
    """The reader's own axes, without those under a metre: no figure uses one,
    and a tree has tens of thousands."""
    n, up = len(at), parent.tolist()
    step = np.zeros(n)
    step[1:] = np.linalg.norm(at[1:] - at[parent[1:]], axis=1)
    step, carried = step.tolist(), step.tolist()
    for i in range(n - 1, 0, -1):
        carried[up[i]] += carried[i]
    on = [-1] * n
    for i in range(1, n):
        p = up[i]
        if on[p] < 0 or carried[i] > carried[on[p]]:
            on[p] = i
    ahead = step[:]
    for i in range(n - 1, -1, -1):
        if on[i] >= 0:
            ahead[i] += ahead[on[i]]
    out = long_axes.last = []
    long_axes.carried = carried
    for i in range(n):
        if i and (on[up[i]] == i or ahead[i] < figures.SIDE - 1e-9):
            continue
        run = [i] if i == 0 else [up[i], i]
        while on[run[-1]] >= 0:
            run.append(on[run[-1]])
        out.append(np.array(run))
    return out
rows, close, age, seeds = sys.argv[1:]; load = lambda f: (lambda d: d.get("traits", {}).get("form", d))(json.load(open(f)))
r = load(rows) | {"neighbourCloseness": float(close)}; near = float(os.environ.get("NEAR", .05))
for s in seeds.split(","):
    p = f"/var/tmp/beech-open/lead/t{os.getpid()}"; json.dump({"traits": {"form": r}}, open(p + ".json", "w"))
    subprocess.run([os.environ.get("GROW", "/var/tmp/beech-open/beech_wood_years"), "european-beech", p + ".json", s, age, "--out", p], check=True, capture_output=True, env=os.environ | {"TRY_TRACE": p, "TRY_YEARS": age})
    t = Grown(f"{p}-{s}-{age}.f32"); m = np.fromfile(p + ".seg", D); os.remove(p + ".seg"); os.remove(f"{p}-{s}-{age}.f32"); m = m[(m["y"] == m["y"].max()) & ((m["flags"].astype(int) & 1) > 0)]
    a, b = (np.stack([m[c + k] for k in "xyz"], 1).astype(float) for c in "bt"); n = 1 + np.ceil(np.linalg.norm(b - a, axis=1) / .02).astype(int); k = np.repeat(np.arange(len(m)), n)
    u = (np.arange(n.sum()) - np.repeat(np.cumsum(n) - n, n)) / np.maximum(n[k] - 1, 1); line = a[k] + (b - a)[k] * u[:, None]; line[:, 2] -= a[:, 2].min(); line[:, 1] *= -1; tree = cKDTree(line)
    out = []
    for x in long_axes(t.parent, t.at)[1:]:
        run = t.at[x[-1]] - t.at[x[0]]; d = np.linalg.norm(run)
        if 1 <= d < 2.5: out.append((t.at[x[len(x) // 2]], F.rise(run)))
    thick = tree.query(t.at[t.r1 > .03][::7])[0]; assert np.median(thick) < .02, "frames do not match"
    at, rise = np.array([o[0] for o in out]), np.array([o[1] for o in out]); d = tree.query(at)[0]; high = at[:, 2] / t.at[:, 2].max(); on = d < near
    show = lambda q: f"{100 * (~on[q]).mean():.0f} % twig rule of {q.sum()}"
    print(f"seed {s}: {show(on | ~on)}; low {show((high > .2) & (high < .6))}, high {show(high >= .6)} | rise grown {np.median(rise[on]) if on.any() else np.nan:.0f} twig {np.median(rise[~on]):.0f} | distance quantiles cm {np.round(100 * np.quantile(d, [.1, .25, .5, .75, .9]), 1)}")
