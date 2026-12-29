"""What a main limb carries beside the trunk under it, from the last traced year.
own_wood.py <out folder> <name>=<preset>,<rows.json>,<seed>,<age>..."""
import json, os, subprocess, sys
import numpy as np
sys.path.insert(0, "/var/tmp/beech-climb/a-beech-s-limbs-are-measured-against-scanned-beeches")
from lives import D
B = "/var/tmp/beech-try/target/ci/examples/beech_wood"
G = 9.81
def wood(name, preset, rows):
    if preset == "ordinary": return json.load(open(rows))["traits"]["wood"]
    w = {"sapwoodRingsLo": 50., "sapwoodRingsHi": 50.}
    for l in open("/var/tmp/beech-try/crates/telperion-core/presets/european-beech.values"):
        if l.startswith("/traits/wood/"): w[l.split("/")[3].split(" ")[0]] = float(l.split("=")[1])
    return w

def last(prefix):
    """The last year's rows only: the file holds every year."""
    m = np.memmap(prefix + ".seg", D, "r"); y = m["y"][-1]
    n = len(m); lo, hi = 0, n
    while lo < hi:
        k = (lo + hi) // 2
        lo, hi = (k + 1, hi) if m["y"][k] < y else (lo, k)
    return np.array(m[lo:])

def carry(r, w):
    """Each living segment's leaf above, metres above, weight above and its moment about the foot, bending wood needed."""
    alive = (r["flags"].astype(int) & 1) > 0
    idx = {k: i for i, k in enumerate(r["k"].tolist())}
    par = [idx.get(p, -1) for p in r["pk"].tolist()]
    n = len(r); leaf, metres = r["leaf"].astype(float) * alive, r["len"].astype(float) * alive
    base = np.stack([r[f"b{a}"] for a in "xyz"], 1).astype(float); tip = np.stack([r[f"t{a}"] for a in "xyz"], 1).astype(float)
    mass = (r["sec"] * r["len"] * w["rhoGreen"] + r["leaf"] * w["leafWetKgM2"]).astype(float) * alive
    q = mass[:, None] * (base + tip) / 2
    for i in range(n - 1, -1, -1):
        p = par[i]
        if p >= 0 and alive[i]:
            leaf[p] += leaf[i]; metres[p] += metres[i]; mass[p] += mass[i]; q[p] += q[i]
    arm = q / np.maximum(mass, 1e-9)[:, None] - base
    moment = G * mass * np.hypot(arm[:, 0], arm[:, 1])
    sigma = w["workingStressMpa"] * 1e6
    bend = np.pi * (4 * moment / (np.pi * sigma)) ** (2 / 3)
    return alive, par, leaf, metres, mass, arm, bend

def table(name, r, w):
    alive, par, leaf, metres, mass, arm, bend = carry(r, w)
    main = ((r["flags"].astype(int) & 8) > 0) & alive
    ls = w["leafPerSapwoodLo"] * 1e4  # m2 leaf a m2 sapwood
    top = r["tz"][alive].max(); z = r["bz"]
    out = []
    for i in np.flatnonzero(alive & ~main):
        p = par[i]
        if p < 0 or not main[p]: continue
        # Length of the limb: along its heaviest line of leaf and wood.
        out.append((z[i], i, p))
    kids = {}
    for i in np.flatnonzero(alive):
        if par[i] >= 0: kids.setdefault(par[i], []).append(i)
    rows = []
    for h, i, p in out:
        L, k = 0., i
        while True:
            L += r["len"][k]; c = kids.get(k)
            if not c: break
            k = max(c, key=lambda j: metres[j])
        if L < 2.5: continue
        s, S = float(r["sec"][i]), float(r["sec"][p])
        rows.append((h / top, L, 200 * np.sqrt(s / np.pi), 200 * np.sqrt(S / np.pi), np.sqrt(s / S), leaf[i], leaf[p], metres[i], mass[i],
                     leaf[i] / ls * 1e4, bend[i] * 1e4, s * 1e4, leaf[p] / ls * 1e4, bend[p] * 1e4, S * 1e4, r["y"][0] - r["birth"][i]))
    a = np.array(rows)
    foot = np.quantile(a[:, 0], 0.02); low = a[(a[:, 0] - foot) / (1 - foot) < 1 / 3]
    trunk = np.flatnonzero(main & (r["bz"] <= 1.3) & (r["tz"] > 1.3))
    print(f"\n== {name}: height {top:.1f} m, trunk {200*np.sqrt(r['sec'][trunk[0]]/np.pi):.0f} cm, leaf {leaf[main].max():.0f} m2, limbs over 2.5 m {len(a)}, in the lower third {len(low)}")
    for what, b in (("low third", low), ("its 8 cm and more", low[low[:, 2] >= 8]), ("its longest five", low[np.argsort(-low[:, 1])[:5]]), ("all limbs", a)):
        if not len(b): continue
        m = np.median(b, 0)
        print(f"{what:18} n {len(b):3} | length {m[1]:.1f} m, {m[2]:.1f} cm on {m[3]:.0f} cm = {m[4]:.2f} | leaf {m[5]:.1f} of {m[6]:.0f} m2 = {np.median(b[:,5]/b[:,6]):.3f} | wood carried {m[7]:.0f} m, {m[8]:.0f} kg | age {m[15]:.0f}")
        print(f"{'':18} cm2: limb pipe {m[9]:.0f} bend {m[10]:.0f} has {m[11]:.0f} (={np.median(b[:,11]/b[:,9]):.1f}x pipe) | trunk pipe {m[12]:.0f} bend {m[13]:.0f} has {m[14]:.0f} (={np.median(b[:,14]/b[:,12]):.1f}x pipe) | even leaf-for-wood ratio would be {np.median(np.sqrt(b[:,5]/b[:,6])):.2f}")
    return a

if __name__ == "__main__":
    out = sys.argv[1]; os.makedirs(out, exist_ok=True)
    for arg in sys.argv[2:]:
        name, spec = arg.split("=", 1); preset, rows, seed, age = spec.split(",")
        p = f"{out}/{name}"
        if os.path.exists(p + ".seg") and "again" in os.environ: os.remove(p + ".seg")
        if not os.path.exists(p + ".npy"):
            subprocess.run([B, preset, rows, seed, age, "--heights"], env=os.environ | {"TRY_TRACE": p}, check=True)
            np.save(p + ".npy", last(p)); os.remove(p + ".seg")
        table(name, np.load(p + ".npy"), wood(name, preset, rows))
