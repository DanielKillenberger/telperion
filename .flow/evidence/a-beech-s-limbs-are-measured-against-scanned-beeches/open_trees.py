"""The Munich beeches as pictures (two sides) and read with the scan reader. open_trees.py pics <seen|unseen> <out.jpg> | read | table"""
import csv, json, os, sys
from concurrent.futures import ProcessPoolExecutor
sys.path[:0] = ["/var/tmp/beech-climb/s", "/var/tmp/beech-climb/a-beech-s-limbs-are-measured-against-scanned-beeches"]
import numpy as np
P, D = "/var/tmp/beech-open/ply/", "/var/tmp/beech-open/read/"
# Split by the table's crown width, every third from the second, before any cloud was looked at.
UNSEEN = ("2023-01-13_74_000068", "2023-01-13_20_000023", "2023-01-13_74_000056", "2023-01-13_74_000036")
SEEN = ("2023-01-13_74_000164", "2023-01-13_74_000045", "2023-01-13_74_000138", "2023-01-13_20_000021", "2023-01-12_65_64_000016", "2023-01-12_65_64_000186", "2023-01-12_65_64_000196", "2023-01-13_20_000022")

def pics(ids, out):
    import matplotlib; matplotlib.use("Agg"); import matplotlib.pyplot as plt
    from yardstick import ply
    ids = [i for i in ids if os.path.exists(f"{P}{i}.ply")]
    fig, ax = plt.subplots(2, len(ids), figsize=(3 * len(ids), 8.6), sharey=True)
    for k, i in enumerate(ids):
        p = ply(f"{P}{i}.ply"); p = p[:: max(len(p) // 400000, 1)]
        for r in (0, 1):
            a = ax[r, k]; a.scatter(p[:, r], p[:, 2], s=.12, c="#2b2622", lw=0); a.set_aspect("equal"); a.set_xlim(-11, 11); a.set_ylim(0, 28); a.set_title(i[8:], fontsize=11)
    fig.tight_layout(); fig.savefig(out, dpi=70)

def one(i):
    import climb as C
    from trace import Traced
    from yardstick import ply
    if os.path.exists(f"{D}{i}.json"): return
    p = ply(f"{P}{i}.ply"); json.dump(C.measured(Traced(p), p), open(f"{D}{i}.json", "w"), default=float)

if __name__ == "__main__":
    if sys.argv[1] == "pics": pics({"seen": SEEN, "unseen": UNSEEN}[sys.argv[2]], sys.argv[3])
    if sys.argv[1] == "read":
        os.makedirs(D, exist_ok=True)
        with ProcessPoolExecutor(2) as pool: list(pool.map(one, [i for i in SEEN if os.path.exists(f"{P}{i}.ply")]))
    if sys.argv[1] == "table":
        T = {t["treeID"]: t for t in csv.DictReader(open("/var/tmp/tree-scans/munich-meta/trees.csv", encoding="utf-8-sig"))}
        for f in sorted(os.listdir(D)):
            t = json.load(open(D + f)); m = lambda k: np.round(np.median(t["figures"][k]), 2) if t["figures"].get(k) else None
            print(f[8:-5], T[f[:-5]]["DBH_m_"], {k: round(v, 2) for k, v in t["tree"].items() if isinstance(v, (int, float))})
            print("    ", {k: float(m(k)) for k in t["figures"] if m(k) is not None and m(k) == m(k)})
