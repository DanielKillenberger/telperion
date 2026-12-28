"""How far a grown fern's fronds are from the scanned ones, by one measure for
both. Each frond is read as a line of 33 points with the blade's own across
direction; each figure is a distribution over fronds, and the gap is the
earth mover's distance between ours and the scan's over the scan's own spread.

  uv run --with numpy python yardstick.py <scan-dir> <fern_views json>...
  uv run --with numpy python yardstick.py <scan-dir> --self   (scan against scan)
"""
import json, struct, sys
import numpy as np

N = 33
unit = lambda v: v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-12)


def scan(folder):
    """The scan's fronds: strips, whose midline is halfway between the edges."""
    g = json.load(open(folder + "/fern_02.gltf"))
    data = open(folder + "/fern_02.bin", "rb").read()

    def read(i):
        a = g["accessors"][i]
        v = g["bufferViews"][a["bufferView"]]
        n = {"SCALAR": 1, "VEC2": 2, "VEC3": 3}[a["type"]]
        t = {5126: "<f4", 5123: "<u2", 5125: "<u4"}[a["componentType"]]
        at = v.get("byteOffset", 0) + a.get("byteOffset", 0)
        return np.frombuffer(data, t, a["count"] * n, at).reshape(-1, n)

    plants = {}
    for node in g["nodes"]:
        prim = g["meshes"][node["mesh"]]["primitives"][0]
        p, uv = read(prim["attributes"]["POSITION"]).astype(float), read(prim["attributes"]["TEXCOORD_0"]).astype(float)
        tri = read(prim["indices"]).reshape(-1, 3).astype(int)
        of = list(range(len(p)))

        def find(i):
            while of[i] != i:
                of[i] = of[of[i]]
                i = of[i]
            return i

        seen = {}
        for i, q in enumerate(np.round(p, 5)):
            of[find(i)] = find(seen.setdefault(tuple(q), i))
        for a, b, c in tri:
            of[find(b)] = find(a)
            of[find(c)] = find(a)
        parts = {}
        for t in tri:
            parts.setdefault(find(t[0]), []).append(t)
        fronds = []
        for part in parts.values():
            part = np.array(part)
            v = uv[part.ravel(), 1]
            line, across = [], []
            # The texture's fronds stand base down: v falls to the tip.
            for level in np.linspace(v.max(), v.min(), 60)[1:-1]:
                cut = []
                for t in part:
                    for i, j in ((0, 1), (1, 2), (2, 0)):
                        a, b = t[i], t[j]
                        if (uv[a, 1] - level) * (uv[b, 1] - level) < 0:
                            s = (level - uv[a, 1]) / (uv[b, 1] - uv[a, 1])
                            cut.append((uv[a, 0] + s * (uv[b, 0] - uv[a, 0]), *(p[a] + s * (p[b] - p[a]))))
                if len(cut) > 1:
                    cut = np.array(sorted(cut))
                    middle = (cut[0, 0] + cut[-1, 0]) / 2
                    line.append([np.interp(middle, cut[:, 0], cut[:, k]) for k in (1, 2, 3)])
                    across.append(cut[-1, 1:] - cut[0, 1:])
            fronds.append(even(np.array(line), unit(np.array(across))))
        plants[node["name"]] = (fronds, 0.0)
    return plants


def ours(path):
    d = json.load(open(path))
    leaves = np.array(d["leaves"], float)
    # A retained leaf base is a run too, of a few points.
    runs = [np.array(r)[:, :3] for r in d["fronds"] if len(r) > 5]
    n = d["leaflets"]
    fronds = []
    for points in runs:
        # A gathered frond has bare points below its first leaflet. The leaves
        # are stored in drawing order, so each is found by where it stands.
        off = np.linalg.norm(leaves[None, :, :3] - points[-n:, None], axis=2)
        assert np.median(off.min(1)) < 0.002, "leaflets stand on their stalk"
        own = leaves[off.argmin(1)]
        # Neighbours leave to either side, so their difference runs across.
        across = unit(own[:, 3:6]) * np.where(np.arange(n) % 2 == 0, 1.0, -1.0)[:, None]
        across = unit(across[:-1] + across[1:])
        bare = np.repeat(across[:1], len(points) - n, 0)
        fronds.append(even(points, np.vstack([bare, across, across[-1:]])))
    top = max((q[1] + q[3] for s in d["stems"] for q in s), default=0.0)
    return fronds, max(top, 0.0)


def even(line, across):
    """Even steps along the line, lightly smoothed as one mesh row is wide."""
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(line, axis=0), axis=1))]
    to = np.linspace(0, s[-1], N)
    line = np.stack([np.interp(to, s, line[:, k]) for k in range(3)], 1)
    across = unit(np.stack([np.interp(to, s, across[:, k]) for k in range(3)], 1))
    soft = line.copy()
    soft[1:-1] = (line[:-2] + 2 * line[1:-1] + line[2:]) / 4
    return soft, across, s[-1]


def figures(frond):
    line, across, length = frond
    run = unit(np.diff(line, axis=0))
    y = line[:, 1] - line[0, 1]
    top = int(np.argmax(y))
    turn = lambda a, b: np.degrees(np.arccos(np.clip((a * b).sum(-1), -1, 1)))
    bend = turn(run[:-1], run[1:])
    # The upright plane through the base that holds the line best.
    flat = (line - line[0])[:, [0, 2]]
    way = np.linalg.svd(flat, full_matrices=False)[2][0]
    aside = flat @ np.array([-way[1], way[0]])
    level = run[:, [0, 2]]
    clear = np.linalg.norm(level, axis=1) > 0.25
    yaw = np.degrees(np.unwrap(np.arctan2(level[clear, 1], level[clear, 0]))) if clear.sum() > 2 else np.zeros(2)
    # The blade's roll about its stem against a frame carried along unturned.
    side, rolls = None, []
    for r, a in zip(run, across[:-1]):
        side = a if side is None else side
        side = unit(side - r * (side @ r))
        a = unit(a - r * (a @ r))
        rolls.append(np.arctan2(np.cross(side, a) @ r, side @ a))
    rolls = np.degrees(np.unwrap(rolls))
    rise = lambda r: np.degrees(np.arcsin(np.clip(unit(r)[1], -1, 1)))
    return {
        "length m": length,
        "rise / length": y[top] / length,
        "highest at": top / (N - 1),
        "tip drop / length": (y[top] - y[-1]) / length,
        "aside / length": np.sqrt((aside**2).mean()) / length,
        "yaw range deg": np.ptp(yaw),
        "bend deg": bend.sum(),
        "bend in outer half": bend[len(bend) // 2 :].sum() / max(bend.sum(), 1e-9),
        "twist range deg": np.ptp(rolls),
        "base slope deg": rise(run[:5].sum(0)),
        "tip slope deg": rise(run[-5:].sum(0)),
        "bearing": np.degrees(np.arctan2(*(line[N // 2] - line[0])[[0, 2]])),
        "foot m": 0.0,
        "_foot": line[0],
    }


def plant(fronds):
    rows = [figures(f) for f in fronds]
    feet = np.array([r.pop("_foot") for r in rows])[:, [0, 2]]
    for r, d in zip(rows, np.linalg.norm(feet - feet.mean(0), axis=1)):
        r["foot m"] = d
    b = np.sort([r.pop("bearing") for r in rows])
    gaps = np.diff(np.r_[b, b[0] + 360]) * len(b) / 360
    l = np.array([r["length m"] for r in rows])
    for r, g in zip(rows, gaps):
        r["ring gap / even"] = g
    for r in rows:
        r["length / longest"] = r["length m"] / l.max()
    return rows


def moved(a, b):
    q = np.linspace(0.02, 0.98, 49)
    return np.abs(np.quantile(a, q) - np.quantile(b, q)).mean()


def table(a, b, what):
    total = []
    print(f"{'':20}{'scan 10 / 50 / 90 %':>26}{what + ' 10 / 50 / 90 %':>28}{'gap':>7}")
    for k in b[0]:
        x, y = np.array([r[k] for r in a]), np.array([r[k] for r in b])
        gap = moved(x, y) / max(y.std(), 1e-9)
        total.append(gap)
        show = lambda v: " / ".join(f"{q:.3g}" for q in np.quantile(v, (0.1, 0.5, 0.9)))
        print(f"{k:20}{show(y):>26}{show(x):>28}{gap:7.2f}")
    print(f"{'MEAN GAP':20}{'':54}{np.mean(total):7.2f}")


if __name__ == "__main__":
    target = {k: plant(f) for k, (f, _) in scan(sys.argv[1]).items()}
    whole = [r for rows in target.values() for r in rows]
    if sys.argv[2] == "--self":
        for k, rows in target.items():
            rest = [r for o, rows in target.items() if o != k for r in rows]
            print(k, len(rows), "fronds")
            table(rows, rest, "it")
    else:
        got = [ours(p) for p in sys.argv[2:]]
        rows = [r for f, _ in got for r in plant(f)]
        print("fronds: scan", [len(r) for r in target.values()], "ours", [len(f) for f, _ in got])
        print("stem above ground m:", [round(t, 3) for _, t in got])
        table(rows, whole, "ours")
