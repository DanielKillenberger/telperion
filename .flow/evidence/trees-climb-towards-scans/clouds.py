"""Munich's text clouds as the reader takes them: strays gone, on their own foot,
thinned to 15 mm as the reader thins our own trees.

  clouds.py <folder of .txt> <folder for .ply> <trees.csv>

A cloud whose height is over half a metre off the dataset's own table is left
out and named: most often parked cars hid the foot of its trunk."""

import csv
import os
import sys
from concurrent.futures import ProcessPoolExecutor

import numpy as np

HEAD = "ply\nformat binary_little_endian 1.0\nelement vertex {}\n"
HEAD += "property float x\nproperty float y\nproperty float z\nend_header\n"


def cloud(path):
    raw = open(path).read()
    columns = len(raw[: raw.index("\n")].split())
    p = np.array(raw.split(), float).reshape(-1, columns)[:, :3]
    p -= [*np.median(p[:, :2], 0), p[:, 2].min()]
    # A quarter metre with fewer points than these is no trunk and no crown.
    n = np.bincount((p[:, 2] / 0.25).astype(int))
    low, high = np.argmax(n >= 60), len(n) - np.argmax(n[::-1] >= 20)
    p = p[(p[:, 2] >= low * 0.25) & (p[:, 2] <= high * 0.25)]
    p[:, 2] -= p[:, 2].min()
    cell = np.floor(p / 0.015).astype(np.int64) @ [1, 100_000, 10_000_000_000]
    return p[np.unique(cell, return_index=True)[1]]


def one(job):
    path, to, height = job
    if os.path.exists(to):
        return None
    p = cloud(path)
    name = os.path.basename(to)
    if not abs(p[:, 2].max() - height) <= 0.5:
        return f"left out {name}: {p[:, 2].max():.1f} m, the table says {height:.1f}"
    with open(to + ".part", "wb") as f:
        f.write(HEAD.format(len(p)).encode() + p.astype("<f4").tobytes())
    os.rename(to + ".part", to)


if __name__ == "__main__":
    texts, plys, table = sys.argv[1:]
    os.makedirs(plys, exist_ok=True)
    with open(table, encoding="utf-8-sig") as f:
        height = {t["treeID"]: float(t["treeHeight_m_"] or "nan") for t in csv.DictReader(f)}
    names = sorted(f[:-4] for f in os.listdir(texts) if f.endswith(".txt"))
    jobs = [(f"{texts}/{n}.txt", f"{plys}/{n}.ply", height[n]) for n in names]
    with ProcessPoolExecutor(2) as pool:
        told = [t for t in pool.map(one, jobs) if t]
    print("\n".join(told), f"\n{len(os.listdir(plys))} clouds of {len(names)}")
