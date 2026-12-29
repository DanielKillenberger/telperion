"""Why a limb stands where it stands: laid, bent by weight, raised by reaction wood, now. why_rise.py <case,...> <weight:right:fixed,...> <seeds>"""
import os, sys, subprocess, json
import numpy as np
from concurrent.futures import ProcessPoolExecutor
sys.path[:0] = ["/var/tmp/beech-open/s"]
from shade_try import CASES, G, W, P, load
K = "year i parent main order born length bx by bz tx ty tz laid bent raised r leaf pa drive".split(); N = {k: j for j, k in enumerate(K)}
AGES = [(8, 12), (25, 35), (70, 90)]; OVER = json.loads(os.environ.get("OVER", "{}")); WOOD = json.loads(os.environ.get("WOOD", "{}"))
def one(j):
    case, arm, s = j; rows, age = CASES[case]; pre = "european-beech"; d = {"traits": {"form": dict(rows or {})}}
    if case == "plane":
        d = json.load(open("/var/tmp/climb/plane-start.json")); d["traits"]["form"] |= {"neighbourCloseness": 0} | load(P); pre = "ordinary"
    d["traits"]["form"] |= OVER
    if WOOD: d["traits"].setdefault("wood", {}); d["traits"]["wood"] |= WOOD
    st = f"{W}/why-{case}-{arm.replace(':','_')}-{s}-{os.getpid()}"; json.dump(d, open(st + ".json", "w")); w, r, f = arm.split(":")
    g = subprocess.run([G, pre, st + ".json", str(s), str(age), "--out", st], capture_output=True, text=True, env=os.environ | {"TRY_BENT": st + ".b", "TRY_YEARS": str(age), "TRY_WEIGHT": w, "TRY_RIGHT": r, "TRY_FIXED": f})
    assert not g.returncode, g.stderr
    a = np.fromfile(st + ".b").reshape(-1, len(K)); [os.remove(x) for x in (st + ".b", st + ".json", f"{st}-{s}-{age}.f32") if os.path.exists(x)]
    row = {int(v): k for k, v in enumerate(a[:, 1])}; par = np.array([row.get(int(p), -1) for p in a[:, 2]]); main = a[:, 3] > 0
    now = np.degrees(np.arcsin(np.clip((a[:, 12] - a[:, 9]) / np.maximum(a[:, 6], 1e-9), -1, 1)))
    kids = [[] for _ in a]; [kids[p].append(k) for k, p in enumerate(par) if p >= 0]
    top = a[:, 12].max(); c = np.median(a[:, [10, 11]], 0); wide = 2 * np.quantile(np.hypot(a[:, 10] - c[0], a[:, 11] - c[1]), .99); out, low = [], []
    for k in np.flatnonzero(~main & (par >= 0)):
        if not main[par[k]]: continue
        line = [k]
        while kids[line[-1]]: line.append(max(kids[line[-1]], key=lambda q: a[q, 16]))
        L = a[line, 6].sum(); lag = age - a[k, 5]
        if a[k, 16] > .03: low.append(a[k, 9])
        if L < 1: continue
        at = np.cumsum(a[line, 6]) / L
        for g_, (lo, hi) in enumerate(AGES):
            if lo <= lag <= hi:
                for t in range(3):
                    q = np.array(line)[(at > t / 3 - 1e-9) & (at <= (t + 1) / 3 + 1e-9)]
                    if len(q): out.append((g_, t, L, *[np.average(v, weights=a[q, 6]) for v in (np.degrees(a[q, 13]), np.degrees(a[q, 14]), np.degrees(a[q, 15]), now[q])], a[k, 9] / top))
    return case, arm, s, np.array(out), (top, wide, min(low) / top if low else np.nan)
if __name__ == "__main__":
    cases, arms, seeds = (x.split(",") for x in sys.argv[1:])
    with ProcessPoolExecutor(int(os.environ.get("WORKERS", 6))) as p: got = list(p.map(one, [(c, a, int(s)) for c in cases for a in arms for s in seeds]))
    print("degrees above level, median over limbs; near / middle / far third of the limb")
    for c in cases:
        for a in arms:
            v = [(o, z) for k, b, s, o, z in got if (k, b) == (c, a)]; o = np.concatenate([x for x, _ in v if len(x)]); z = np.mean([y for _, y in v], 0)
            print(f"{c} weight:righting:fixed-aim {a}   tall {z[0]:.1f} wide {z[1]:.1f} first limb {z[2]:.2f}")
            for g in range(3):
                q = [o[(o[:, 0] == g) & (o[:, 1] == t)] for t in range(3)]
                if not len(q[0]): print(f"   {AGES[g]}: none"); continue
                f = lambda col: " / ".join(f"{np.median(x[:, col]):4.0f}" for x in q)
                print(f"   age {AGES[g][0]}-{AGES[g][1]}: n {len(q[0]):4} long {np.median(q[0][:, 2]):4.1f} | laid {f(3)} | weight {f(4)} | reaction {f(5)} | now {f(6)}")
