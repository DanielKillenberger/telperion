"""Crown radius at each height, from bare points: scans and grown trees by one reader."""
import csv, glob, json, os, re, sys
import numpy as np
from concurrent.futures import ProcessPoolExecutor
from scipy.spatial import ConvexHull

def ply(p):
    f = open(p, "rb"); n = 0; names = []; types = []
    while True:
        l = f.readline().decode("latin1").strip()
        if l.startswith("format"): assert "binary_little" in l, l
        if l.startswith("element"): el = l.split()[1]; n = int(l.split()[2]) if el == "vertex" else n
        if l.startswith("property") and el == "vertex": names.append(l.split()[-1]); types.append(l.split()[1])
        if l == "end_header": break
    t = {"float": "<f4", "float32": "<f4", "double": "<f8", "uchar": "u1", "uint8": "u1", "int": "<i4", "ushort": "<u2", "short": "<i2", "uint": "<u4", "char": "i1"}
    d = np.fromfile(f, np.dtype([(a, t[b]) for a, b in zip(names, types)]), count=n)
    return np.stack([d["x"], d["y"], d["z"]], 1).astype(float)

def bands(q, H, k=20):
    """Radius of the hull's area in k bands of height; the trunk's place is taken from the foot."""
    r = np.full(k, np.nan)
    for i in range(k):
        s = q[(q[:, 2] >= H * i / k) & (q[:, 2] < H * (i + 1) / k)][:, :2]
        if len(s) > 60:
            c = np.median(s, 0); d = np.linalg.norm(s - c, axis=1); s = s[d <= np.percentile(d, 99.5)]
            r[i] = np.sqrt(ConvexHull(s).volume / np.pi)
    return r

def told(q, name):
    q = q[~np.isnan(q).any(1)]; z0 = np.percentile(q[:, 2], .01); q = q - [0, 0, z0]
    H = np.percentile(q[:, 2], 99.995); r = bands(q, H)
    return dict(name=name, H=float(H), r=[float(x) for x in r])

def scan(p): return told(ply(p), os.path.basename(p)[:-4])

def wood(p, name):
    b = np.fromfile(p, "<f4").reshape(-1, 6).astype(float); par = b[:, 0].astype(int); k = par >= 0
    A = b[par[k]][:, [1, 3, 2]]; B = b[k][:, [1, 3, 2]]; n = np.maximum((np.linalg.norm(B - A, axis=1) / .03).astype(int), 1)
    i = np.repeat(np.arange(len(n)), n); t = (np.concatenate([np.arange(m) for m in n]) + .5) / n[i]
    return told(A[i] + (B - A)[i] * t[:, None], name)

if __name__ == "__main__":
    fs = sorted(glob.glob("/var/tmp/beech-scans/drought/trees/*.ply") + glob.glob("/var/tmp/beech-scans/fresh/*.ply") + glob.glob("/var/tmp/beech-open/ply/*.ply") + glob.glob("/var/tmp/beech-open/unseen/*.ply"))
    with ProcessPoolExecutor(6) as ex: out = list(ex.map(scan, fs))
    born = {}
    for l in csv.DictReader(open("/var/tmp/beech-scans/drought/g/growth_data_intense.csv")):
        k = l["tree_id"]; y = int(l["year"]); born.setdefault(k, [9999, 0, 0])
        if y < born[k][0]: born[k][0] = y; born[k][2] = float(l["dbh_spring"]) if l["dbh_spring"] not in ("NA", "") else 0
        if l["dbh_spring"] not in ("NA", ""): born[k][1] = max(born[k][1], float(l["dbh_spring"]))
    for t in out:
        m = re.match(r"(\d{4})_(\d\d)_float", t["name"]); b = born.get(m[1] + m[2]) if m else None
        t["since"], t["dbh"], t["at"] = b or (0, 0, 0)
    json.dump(out, open("/var/tmp/boughs/prof.json", "w"))
    for t in sorted(out, key=lambda t: t["H"]):
        print(f"{t['name'][:28]:28} H {t['H']:5.1f} rings since {t['since']} (dbh then {t['at']:.0f}, now {t['dbh']:.0f}) r/H:", " ".join("  . " if x != x else f"{x/t['H']:.2f}"[1:].rjust(4) for x in t["r"]))
