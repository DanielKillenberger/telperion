"""Does one leader win? From one growth: at each age the leader's top over the top of the next strongest limb, and the limbs with over 10 % of the leaf.
leader.py <base.json> <closeness> <ages> <seeds> [set.json...]   env ONE=1: the four rows that touch the leader, one at a time"""
import json, os, subprocess, sys, time
from concurrent.futures import ProcessPoolExecutor
import numpy as np
sys.path[:0] = ["/var/tmp/beech-climb/a-beech-s-limbs-are-measured-against-scanned-beeches"]
from lives import D
G, T = os.environ.get("GROW", "/var/tmp/beech-open/beech_wood_years"), "/var/tmp/beech-open/lead"; os.makedirs(T, exist_ok=True)
PIC = os.environ.get("PIC")
def draw(names, seeds, ages):
    """The bare wood of each growth as lines, beside the lone beech of env PHOTO."""
    import matplotlib; matplotlib.use("Agg"); import matplotlib.pyplot as plt; from matplotlib.collections import LineCollection
    cols = [(n, s) for n in names for s in seeds]; fig, ax = plt.subplots(len(ages), len(cols) + 1, figsize=(3 * len(cols) + 3, 3.1 * len(ages)), squeeze=False); im = plt.imread(os.environ["PHOTO"])[:600, :600]
    for i, a in enumerate(ages):
        ax[i, 0].imshow(im); ax[i, 0].axis("off")
        for (n, s), x in zip(cols, ax[i, 1:]):
            q = np.load(f"{T}/{n}-{s}-{a}.npy"); x.add_collection(LineCollection(np.stack([q[:, [0, 2]], q[:, [3, 5]]], 1), linewidths=np.maximum(2 * np.sqrt(q[:, 6] / np.pi) * 72 * 2.9 / 44, .12), colors="#2b2622")); x.set_aspect("equal"); x.set_xlim(-22, 22); x.set_ylim(0, 42); x.set_title(f"{n} seed {s}, {a} y", fontsize=10)
    fig.tight_layout(); fig.savefig(PIC, dpi=65)
def one(j):
    name, rows, seed, ages = j; rows = dict(rows); env = rows.pop("env", {}); p = f"{T}/{os.getpid()}"
    json.dump({"traits": {"form": rows}}, open(p + ".json", "w"))
    if os.path.exists(p + ".seg"): os.remove(p + ".seg")
    t = time.time(); d = subprocess.run([G, "european-beech", p + ".json", str(seed), str(ages[-1]), "--heights"], env=os.environ | env | {"TRY_TRACE": p, "TRY_YEARS": ",".join(str(a - k) for a in ages for k in (0, 1))}, capture_output=True, text=True, timeout=110)
    if d.returncode: return name, {"bad": d.stderr[-150:]}
    m = np.fromfile(p + ".seg", D); os.remove(p + ".seg"); out = {}
    for a in ages:
        y = m["y"][m["y"] <= a]
        if not len(y): continue
        r = m[m["y"] == y.max()]; on = (r["flags"].astype(int) & 1) > 0; main = ((r["flags"].astype(int) & 8) > 0) & on
        ix = {k: i for i, k in enumerate(r["k"].tolist())}; par = [ix.get(k, -1) for k in r["pk"].tolist()]; leaf = r["leaf"].astype(float) * on; top = np.where(on, r["tz"], 0).astype(float)
        for i in range(len(r) - 1, -1, -1):
            if par[i] >= 0 and on[i]: leaf[par[i]] += leaf[i]; top[par[i]] = max(top[par[i]], top[i])
        par = np.array(par); s = np.flatnonzero(on & ~main & (par >= 0)); s = s[main[par[s]]]; all_ = leaf[main].max(); b = s[np.argmax(leaf[s])]
        t0 = np.flatnonzero(main & (r["bz"] <= 1.3) & (r["tz"] > 1.3))[0]; tall = r["tz"][on].max(); w = np.quantile(np.hypot(r["tx"][on], r["ty"][on]), .99) * 2
        if PIC: q = r[on]; np.save(f"{T}/{name}-{seed}-{a}.npy", np.stack([q[c] - (r[c][t0] if c[1] != "z" else 0) for c in ("bx", "by", "bz", "tx", "ty", "tz")] + [q["sec"]], 1).astype(np.float32))
        out[a] = [tall, w, 200 * np.sqrt(r["sec"][t0] / np.pi), r["tz"][main].max() - top[b], leaf[b] / all_, (leaf[s] > .1 * all_).sum(), np.sqrt(r["sec"][b] / r["sec"][par[b]]), r["bz"][b] / tall, r["pa"][main].max()]
    out["s"] = time.time() - t
    return name, out
if __name__ == "__main__":
    base, close, ages, seeds, *files = sys.argv[1:]; ages = [int(a) for a in ages.split(",")]; load = lambda f: (lambda d: d.get("traits", {}).get("form", d))(json.load(open(f)))
    b = load(base) | {"neighbourCloseness": float(close)}; sets = {"as it is": {}} | {os.path.basename(f)[:-5]: load(f) for f in files}
    if os.environ.get("ONE"): sets |= {f"{k} {v}": {k: v} for k, vs in {"apicalRelax": (0, 1), "apicalRelaxHeightM": (8, 60), "crownArrest": (0, .8, 1), "sympodialAbort": (0, .3, .8), "paAgingRate": (0, .02), "apicalControl": (.1, .7)}.items() for v in vs}
    with ProcessPoolExecutor(int(os.environ.get("WORKERS", 4))) as p: got = list(p.map(one, [(n, b | r | {"neighbourCloseness": float(close)}, int(s), ages) for n, r in sets.items() for s in seeds.split(",")]))
    print(f"{'':26} age  tall  wide trunk | leader over next | its leaf  limbs>10%  its thickness  foot | leader's pa")
    for n in sets:
        g = [x for m, x in got if m == n]; bad = [x["bad"] for x in g if "bad" in x]
        if bad: print(n, bad[0]); g = [x for x in g if "bad" not in x]
        for a in ages:
            v = [x[a] for x in g if a in x]
            if v: m = np.mean(v, 0); print(f"{n if a == ages[0] else '':26} {a:3} {m[0]:5.1f} {m[1]:5.1f} {m[2]:5.0f} | {m[3]:6.1f} m         | {m[4]:.2f}     {m[5]:.1f}        {m[6]:.2f}          {m[7]:.2f} | {m[8]:.2f}")
    if PIC: draw(list(sets), seeds.split(","), ages)
    print("seconds a tree", round(np.mean([x["s"] for _, x in got if "s" in x]), 1))
