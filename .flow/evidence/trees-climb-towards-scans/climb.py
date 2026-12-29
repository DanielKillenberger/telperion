"""A species' form rows climb towards laser scans of real trees.

  climb.py scans  <species.json>                every scan's figures, once
  climb.py prove  <species.json> [rows.json]...           which figures the reader gives back
  climb.py climb  <species.json> <minutes> <seed> [rows.json]   search the form rows, from there
  climb.py table  <species.json> <name>=<rows.json>...  every set beside the scans

The reader is the beech's (`../a-beech-s-limbs-are-measured-against-scanned-beeches`).
A species' file names its start, its scans' readings, the split drawn before the
first look, its size bands and the rows left free. The search reads our trees'
own wood; `prove` and `table` read them as points, as a scan is read.
Needs numpy and scipy. Run with `python -I`."""

import json
import os
import resource
import subprocess
import sys
import time
import warnings
from concurrent.futures import ProcessPoolExecutor

for name in ("OMP_NUM_THREADS", "OPENBLAS_NUM_THREADS"):
    os.environ[name] = "1"
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(HERE + "/../../..")
sys.path[:0] = [HERE, HERE + "/../a-beech-s-limbs-are-measured-against-scanned-beeches"]
import figures  # noqa: E402
import yardstick as Y  # noqa: E402
from figures import read  # noqa: E402
from search import Search  # noqa: E402
from trace import Grown, Traced  # noqa: E402

warnings.filterwarnings("ignore")
ALL_AXES = figures.axes
GROW = ROOT + "/target/ci/examples/beech_wood"
WORK = "/var/tmp/climb/work"
SEARCH, SHOWN = (1, 2, 3), tuple(range(11, 20))
# Each family of figures counts once, however many figures it has.
FAMILIES = {
    "angles": ("angle at the trunk", "angle, middle third", "angle, last third"),
    "shoots": ("rise of a shoot, lower crown", "rise of a shoot, upper crown"),
    "forks": ("side branches a metre of limb", "thinner way over thicker"),
    "limbs": ("limbs a metre of crown", "gap around the trunk over even"),
    "lengths": tuple(f"limb length, {k} crown" for k in ("low", "middle", "high")),
    "thickness": tuple(f"limb over trunk, {k} crown" for k in ("low", "middle", "high")),
    "course": ("winding", "turning deg/m"),
    "trunk": tuple(f"trunk at {t / 10:.1f}" for t in range(1, 10)),
    "crown": tuple(f"crown half width {k / 10:.1f}-{(k + 1) / 10:.1f}" for k in range(10)),
    "balance": ("crown off its foot", "narrow sides over wide"),
    "fullness": ("wood a metre of limb",),
    "bough": ("reach of a lone bough",),
    "size": ("height", "breast"),
}
FAR = 4.0


def grown(species, rows, seed, age, how="true"):
    """One tree, read from its own wood or, as a scan is, from points."""
    os.makedirs(WORK, exist_ok=True)
    stem = f"{WORK}/{os.getpid()}"
    family = json.load(open(species["start"]))
    family["traits"]["form"].update(rows)
    with open(stem + ".json", "w") as f:
        json.dump(family, f)
    call = [GROW, "ordinary", stem + ".json", str(seed), str(age), "--out", stem]
    done = subprocess.run(call, capture_output=True, text=True, timeout=20, preexec_fn=held_small)
    if done.returncode:
        return None
    path = f"{stem}-{seed}-{age}.f32"
    tree = Grown(path)
    os.remove(path)
    if len(tree.at) > 1_500_000:
        return None
    if how == "true":
        return measured(tree, celled(tree.wood()))
    # A species whose scans show its shoots, and whose own are drawn too thin, says 0.
    p = tree.points(seed, *((species.get("thinnest", 0.005), 0.3) if how == "hard" else ()))
    p -= [0, 0, p[:, 2].min()]
    return measured(Traced(p), p)


def celled(wood):
    """The wood's 20 cm cells, each once and in the reader's order: it keeps no
    more of the wood than this, and sorts whole rows to get there."""
    k = np.floor(wood / 0.2).astype(np.int64) + 1000
    k = np.unique(k @ [100_000_000, 10_000, 1])
    return (np.stack([k // 100_000_000, k // 10_000 % 10_000, k % 10_000], 1) - 1000 + 0.5) * 0.2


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


figures.axes = long_axes


def held_small():
    """A tree that runs away is a failed try, not a full computer."""
    resource.setrlimit(resource.RLIMIT_AS, (1_300_000_000,) * 2)


def measured(tree, wood):
    """The reader's figures and the ones it lacks: how steeply the shoots of one
    to two and a half metres rise from foot to tip, the wood on a metre of limb,
    how evenly the crown stands over its foot; and height and trunk."""
    told, top = read(tree, wood), tree.at[:, 2].max()
    low, high = FAMILIES["shoots"]
    shoots = {low: [], high: []}
    for a in long_axes.last[1:]:
        run = tree.at[a[-1]] - tree.at[a[0]]
        if np.linalg.norm(run) < figures.LIMB:
            shoots[high if tree.at[a[0], 2] > 0.6 * top else low].append(figures.rise(run))
    # How much wood a limb carries for its length: the beech's crown was too thin in it.
    trunk, wood_a_metre = set(long_axes.last[0].tolist()), []
    for a in long_axes.last[1:]:
        length = np.linalg.norm(np.diff(tree.at[a], axis=0), axis=1).sum()
        if a[0] in trunk and length >= figures.LIMB:
            wood_a_metre.append(long_axes.carried[a[1]] / length)
    told["figures"] |= shoots | {"wood a metre of limb": wood_a_metre}
    told["figures"] |= dict(zip(FAMILIES["balance"], balance(tree.at[0], wood, top)))
    return sized(told)


def balance(foot, wood, top):
    """The reader's crown width is the middle of twelve sides round the crown's
    own middle, so a leaning or one-sided tree reads as a round one. Here: the
    crown's middle off the trunk's foot, over the height; and round that middle
    the third narrowest side over the third widest, in its lower and upper half."""
    k = np.unique(np.floor(wood / 0.2).astype(np.int64), axis=0)
    at = (k + 0.5) * 0.2
    crown = at[at[:, 2] >= 0.3 * top]
    middle = crown[:, :2].mean(0)
    off = crown[:, :2] - middle
    side = np.floor((np.arctan2(off[:, 1], off[:, 0]) / (2 * np.pi) + 0.5) * 12).astype(int) % 12
    far, band = np.hypot(*off.T), crown[:, 2] >= 0.6 * top
    even = []
    for b in (False, True):
        here = [far[(band == b) & (side == s)] for s in range(12)]
        reach = np.sort([np.quantile(h, 0.98) if len(h) else 0 for h in here])
        even.append(reach[2] / reach[9] if reach[9] else 0)
    return [float(np.hypot(*(middle - foot[:2])) / top)], [float(np.mean(even))]


def sized(tree):
    """Height and trunk beside the shares, as figures like any other."""
    for key in FAMILIES["size"]:
        v = tree["tree"][key]
        tree["figures"][key] = [v] if v == v else []
    return tree


def scan_job(job):
    cloud, told = job
    p = Y.ply(cloud)
    p -= [*np.median(p[:, :2], 0), p[:, 2].min()]
    told_of = measured(Traced(p), p)
    with open(told, "w") as f:
        json.dump(told_of, f, default=float)


def scans(species):
    os.makedirs(species["read"], exist_ok=True)
    names = [n[:-4] for n in sorted(os.listdir(species["ply"])) if n.endswith(".ply")]
    jobs = [(f"{species['ply']}/{n}.ply", f"{species['read']}/scan-{n}.json") for n in names]
    jobs = [j for j in jobs if not os.path.exists(j[1])]
    with ProcessPoolExecutor(species.get("workers", 4)) as pool:
        list(pool.map(scan_job, jobs))
    print("read", len(jobs), "of", len(names))


class Band:
    """The scans of one size, halved, and how far they lie apart."""

    def __init__(self, species, band):
        split = json.load(open(species["split"]))
        half = {n: [] for n in ("fit", "unseen")}
        for n, ids in split.items():
            for i in ids:
                path = f"{species['read']}/scan-{i}.json"
                if i in species.get("out", {}) or not os.path.exists(path):
                    continue
                tree = sized(json.load(open(path)))
                # Parked cars hide some trunks at 1.3 m: there the dataset's own.
                trunk = tree["tree"]["breast"]
                trunk = trunk if trunk == trunk and trunk else species["trunk"].get(i, 0)
                if band["trunk"][0] <= trunk < band["trunk"][1]:
                    half[n].append(tree | {"id": i})
        self.name, self.ages = band["name"], band["ages"]
        self.fit, self.unseen = half["fit"], half["unseen"]
        self.scale = {}
        for f in self.fit[0]["figures"]:
            v, w = Y.pooled(self.fit, f)
            self.scale[f] = Y.spread(v, w) if len(v) > 2 else np.nan
        kept = f"{species['read']}/kept-{self.name}.json"
        self.kept = json.load(open(kept)) if os.path.exists(kept) else list(self.scale)
        self.kept = [f for f in self.kept if f not in species["incomparable"]]
        # Climbed on one family alone, a species shows how far its rows reach in it.
        only = [f for n in species.get("only", ()) for f in FAMILIES[n]]
        self.kept = [f for f in self.kept if f in only or not only]

    def far(self, trees, against, figure):
        """The set's distance and its middle tree's: a set of trees all alike
        fails the first, a set of lone oddities the second."""
        by = self.scale[figure]
        whole = Y.gap(trees, against, figure, by)
        each = [Y.gap([t], against, figure, by) for t in trees]
        each = [min(e, FAR) if e == e else FAR for e in each]
        return min(whole, FAR) if whole == whole else FAR, float(np.median(each))

    def loss(self, trees, against=None):
        """The mean over the families of figures, and each family's own."""
        told = {}
        for family, figures in FAMILIES.items():
            figures = [f for f in figures if f in self.kept and self.scale[f] == self.scale[f]]
            if figures:
                told[family] = np.mean([np.mean(self.far(trees, against or self.fit, f)) for f in figures])
        return float(np.mean(list(told.values()))), told


def tree_job(job):
    try:
        return grown(*job)
    except (subprocess.TimeoutExpired, ValueError, IndexError):
        return None


def jobs_of(species, bands, point, seeds, how="true"):
    rows = {**species["fixed"], **point["rows"]}
    return [(species, rows, s, point["ages"][b.name], how) for b in bands for s in seeds]


def score(bands, trees, seeds):
    """The bands' mean loss of a point whose trees come in `jobs_of`'s order."""
    told = {}
    for k, b in enumerate(bands):
        mine = trees[k * len(seeds) : (k + 1) * len(seeds)]
        if any(t is None for t in mine):
            return FAR, {}
        told[b.name] = b.loss(mine)
    return float(np.mean([t[0] for t in told.values()])), {n: t[1] for n, t in told.items()}


def box(species, bands):
    """Every free number's name, low and high end: the rows, then the ages."""
    out = [(k, *v) for k, v in species["rows"].items()]
    return out + [(f"age {b.name}", *b.ages) for b in bands]


def point_of(names, x):
    v = {n: lo + (hi - lo) * float(u) for (n, lo, hi), u in zip(names, x)}
    rows = {n: round(u, 5) for n, u in v.items() if not n.startswith("age ")}
    return {"rows": rows, "ages": {n[4:]: round(u) for n, u in v.items() if n.startswith("age ")}}


def climb(species, minutes, seed, since=None):
    bands = [Band(species, b) for b in species["bands"]]
    names = box(species, bands)
    start = json.load(open(species["start"]))["traits"]["form"]
    first = {**{k: start.get(k, 0.0) for k in species["rows"]}}
    first |= {f"age {n}": a for n, a in species["start_ages"].items()}
    if since:
        first |= since["rows"] | {f"age {n}": a for n, a in since["ages"].items()}
    x0 = [np.clip((first[n] - lo) / (hi - lo), 0, 1) for n, lo, hi in names]
    search = Search(x0, 0.1 if since else 0.2, seed, 16)
    log = open(f"{species['out_dir']}/climb-{seed}.jsonl", "w")
    began, best = time.time(), (np.inf, None)
    with ProcessPoolExecutor(species.get("workers", 4)) as pool:
        while time.time() - began < 60 * minutes:
            x = search.ask()
            if search.round == 0:
                x[0] = x0
            # New seeds each round, so that no row is fitted to one tree's luck.
            seeds = [int(s) for s in search.rng.integers(100, 10_000, len(SEARCH))]
            points = [point_of(names, v) for v in x]
            trees = list(pool.map(tree_job, [j for p in points for j in jobs_of(species, bands, p, seeds)]))
            each = len(bands) * len(seeds)
            losses = [score(bands, trees[k * each : (k + 1) * each], seeds)[0] for k in range(len(x))]
            search.tell(x, losses)
            middle = point_of(names, np.clip(search.m, 0, 1))
            log.write(json.dumps({"round": search.round, "loss": losses, "middle": middle}) + "\n")
            log.flush()
            if search.round % 5 == 1:
                spent = (time.time() - began) / 60
                print(
                    f"{spent:5.1f} min round {search.round} median {np.median(losses):.3f} best {min(losses):.3f} step {search.step:.3f}",
                    flush=True,
                )
        # The middles of the last rounds and the best draws, proved on seeds none was chosen by.
        rounds = [json.loads(r) for r in open(log.name)]
        tries = [r["middle"] for r in rounds[-1 :: -max(len(rounds) // 12, 1)][:8]]
        jobs = [j for p in tries for j in jobs_of(species, bands, p, range(21, 29))]
        trees = list(pool.map(tree_job, jobs))
        for k, p in enumerate(tries):
            got = score(bands, trees[k * 8 * len(bands) : (k + 1) * 8 * len(bands)], range(8))[0]
            print("proved", round(got, 3), p["ages"])
            best = min(best, (got, p), key=lambda b: b[0])
    path = f"{species['out_dir']}/best-{seed}.json"
    json.dump(best[1] | {"loss": best[0]}, open(path, "w"), indent=1)
    print("wrote", path, "loss", round(best[0], 3))


def prove(species, points):
    """What the points give back of our trees, both whole and thinned: three of
    each set of rows, so that what counts does not hang on one set's trees."""
    bands = [Band(species, b) for b in species["bands"]]
    seeds = (31, 32, 33)
    # Tracing a big tree's points takes 2 GB.
    with ProcessPoolExecutor(2) as pool:
        got = {}
        for how in ("true", "plain", "hard"):
            jobs = [j for b in bands for p in points for j in jobs_of(species, [b], p, seeds, how)]
            got[how] = pool.map(tree_job, jobs)
        got = {how: list(t) for how, t in got.items()}
    each = len(seeds) * len(points)
    for k, b in enumerate(bands):
        cut = slice(each * k, each * k + each)
        true = got["true"][cut]
        kept = []
        print(f"\n{b.name}: {len(b.fit)} scans to fit, {len(b.unseen)} unseen")
        for f, by in b.scale.items():
            whole = [t for t in true if t["figures"][f]]
            line, good = f"{f:34}", len(whole) >= each / 2 and by == by
            for how in ("plain", "hard"):
                e = [Y.gap([a], [t], f, by) for a, t in zip(got[how][cut], true)]
                e = [x for x in e if x == x]
                v = [Y.quantiles(*Y.pooled(s, f), 0.5) if len(Y.pooled(s, f)[0]) else np.nan for s in (true, got[how][cut])]
                line += f"{v[0]:9.3g}{v[1]:9.3g}{np.mean(e) if e else np.nan:7.2f}"
                good = good and len(e) >= Y.MOST * len(whole) and np.mean(e) <= Y.BACK
            kept += [f] * bool(good)
            print(line, "" if good else "  dropped")
        # Trunk and height match the trees by size, so they stay whatever their spread.
        kept = [f for f in kept if f not in FAMILIES["size"]] + list(FAMILIES["size"])
        json.dump(kept, open(f"{species['read']}/kept-{b.name}.json", "w"))


def table(species, sets):
    """Each set of rows grown at nine seeds nothing was chosen by, read as
    points, against the half it was fitted to and against the unseen half."""
    bands = [Band(species, b) for b in species["bands"]]
    with ProcessPoolExecutor(2) as pool:
        run = {n: pool.map(tree_job, jobs_of(species, bands, p, SHOWN, "plain")) for n, p in sets.items()}
        run = {n: list(t) for n, t in run.items()}
    told = {}
    for k, b in enumerate(bands):
        cut = slice(k * len(SHOWN), (k + 1) * len(SHOWN))
        ours = {n: [t for t in trees[cut] if t] for n, trees in run.items()}
        everyone = {"fitted": b.fit, "unseen": b.unseen, **ours}
        print(f"\n== {b.name}: {len(b.fit)} scans fitted, {len(b.unseen)} unseen; against the unseen half")
        print(f"{'':32}" + "".join(f"{n:>27}" for n in everyone))
        for f in b.scale:
            line = f"{f:32}"
            for n, t in everyone.items():
                v = Y.pooled(t, f)
                q = "/".join(f"{x:.3g}" for x in Y.quantiles(*v, (0.1, 0.5, 0.9))) if len(v[0]) else "-"
                line += f"{q:>20}{np.mean(b.far(t, b.unseen, f)):7.2f}"
            print(line, "" if f in b.kept else "  not in the mean")
        told[b.name] = {n: b.loss(t, b.unseen) for n, t in everyone.items() if n != "unseen"}
        # A real tree against the others of its own half: the finish line.
        real = [b.loss([t], [o for o in b.unseen if o is not t])[0] for t in b.unseen]
        for n, (mean, by) in told[b.name].items():
            one = [b.loss([t], b.unseen)[0] for t in everyone[n]]
            print(f"{n:10} set {mean:.2f}; each tree {np.round(one, 2)}; " + " ".join(f"{k} {v:.2f}" for k, v in by.items()))
        print(f"{'real':10} each unseen tree against the others {np.round(real, 2)}, middle {np.median(real):.2f}")


if __name__ == "__main__":
    what, path, *rest = sys.argv[1:]
    species = json.load(open(path))
    started = {"rows": {}, "ages": species["start_ages"]}
    if what == "scans":
        scans(species)
    elif what == "prove":
        prove(species, [started, *(json.load(open(f)) for f in rest)])
    elif what == "climb":
        since = json.load(open(rest[2])) if len(rest) > 2 else None
        climb(species, float(rest[0]), int(rest[1]), since)
    else:
        sets = {"start": started}
        sets |= {n: json.load(open(f)) for n, f in (r.split("=") for r in rest)}
        table(species, sets)
