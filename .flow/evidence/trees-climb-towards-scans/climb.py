"""A species' form rows climb towards laser scans of real trees.

  climb.py scans  <species.json>                every scan's figures, once
  climb.py prove  <species.json> [rows.json]...           which figures the reader gives back
  climb.py climb  <species.json> <minutes> <seed> [rows.json [resume]]   search the form rows, from there; or go on with a stopped one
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
import limits as L  # noqa: E402
import yardstick as Y  # noqa: E402
from measure import ALWAYS, FAMILIES, FULL, SEEN, celled, filled, measured, sized  # noqa: E402
from search import Search  # noqa: E402
from trace import Grown, Traced  # noqa: E402

warnings.filterwarnings("ignore")
GROW = ROOT + "/target/ci/examples/climb_wood"
WORK = "/var/tmp/climb/work"
SEARCH, SHOWN = (1, 2, 3), tuple(range(11, 20))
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
    leafy = np.fromfile(path[:-3] + "twig", "<f4").reshape(-1, 4).astype(float)
    os.remove(path)
    os.remove(path[:-3] + "twig")
    if len(tree.at) > 1_500_000:
        return None
    wood = tree.wood()
    held = {"held": L.held(tree, wood, done.stdout, leafy)}
    if how == "true":
        told = measured(tree, celled(wood))
        told["figures"][FULL] = [filled(wood) * SEEN]
        return told | held
    # A species whose scans show its shoots, and whose own are drawn too thin, says 0.
    p = tree.points(seed, *((species.get("thinnest", 0.005), 0.3) if how == "hard" else ()))
    p -= [0, 0, p[:, 2].min()]
    told = measured(Traced(p), p)
    told["figures"][FULL] = [filled(wood) * SEEN]
    return told | held


def held_small():
    """A tree that runs away is a failed try, not a full computer."""
    resource.setrlimit(resource.RLIMIT_AS, (1_300_000_000,) * 2)


def cloud(path):
    p = Y.ply(path)
    return p - [*np.median(p[:, :2], 0), p[:, 2].min()]


def scan_job(job):
    path, told = job
    p = cloud(path)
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
        half = {n: [] for n in split}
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
        # A half read often enough to steer by is seen: once a fresh one is set
        # aside, both old halves are fitted and the fresh one judges.
        if "fresh" in half:
            self.fit, self.unseen = self.fit + self.unseen, half["fresh"]
        self.scale = {}
        for f in self.fit[0]["figures"]:
            v, w = Y.pooled(self.fit, f)
            self.scale[f] = Y.spread(v, w) if len(v) > 2 else np.nan
        kept = f"{species['read']}/kept-{self.name}.json"
        self.kept = json.load(open(kept)) if os.path.exists(kept) else list(self.scale)
        # What a species' file counts by name, whatever the proof says of it.
        self.kept += [f for f in species.get("counted", ()) if f not in self.kept]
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

    def limits(self, species, today):
        """Twig and thin wood at today's preset, a parted top at the most parted scan.
        Nineteen of twenty of today's trees stay under: the plane's thin wood
        swings so far from seed to seed that at its mean today's own trees broke
        the limit, and at its worst a climb could have ten times the middle."""
        most = {n: float(np.quantile([t["held"][n] for t in today], 0.95)) for n in (L.TWIG, L.THIN)}
        if species.get("parted"):
            most[L.PARTED] = max(L.parted(cloud(f"{species['ply']}/{t['id']}.ply")) for t in self.fit)
        return most

    def floor(self, today):
        """The least height of any climbed tree: today's middle tree's or the low
        end of the scans, their lowest tenth's, whichever is higher. Most figures
        are shares of the height, so without it a dwarf scores well."""
        return max(np.median([t["tree"]["height"] for t in today]), np.quantile([t["tree"]["height"] for t in self.fit], 0.1))

    def short(self, trees):
        """How far a set's shortest tree is under the floor, 0 where none is."""
        return float(max(self.least_height / min(t["tree"]["height"] for t in trees) - 1, 0))

    def loss(self, trees, against=None, more=()):
        """The mean over the families of figures, and each family's own. `more`
        is (figures, times): those figures as so many families on top."""
        told = {}
        for family, figures in FAMILIES.items():
            figures = [f for f in figures if f in self.kept and self.scale[f] == self.scale[f]]
            if figures:
                told[family] = np.mean([np.mean(self.far(trees, against or self.fit, f)) for f in figures])
        every = list(told.values())
        for figures, times in more:
            figures = [f for f in figures if f in self.kept]
            every += [np.mean([np.mean(self.far(trees, against or self.fit, f)) for f in figures])] * times
        return float(np.mean(every)), told


def tree_job(job):
    try:
        return grown(*job)
    except (subprocess.TimeoutExpired, ValueError, IndexError):
        return None


def jobs_of(species, bands, point, seeds, how="true"):
    rows = {**species["fixed"], **point["rows"]}
    return [(species, rows, s, point["ages"][b.name], how) for b in bands for s in seeds]


def score(species, bands, trees, seeds):
    """The bands' mean loss of a point whose trees come in `jobs_of`'s order.
    One that breaks a limit is worse than any that keeps them all."""
    told, broken = {}, 0.0
    for k, b in enumerate(bands):
        mine = trees[k * len(seeds) : (k + 1) * len(seeds)]
        if any(t is None for t in mine):
            return 1000.0, {}
        told[b.name] = b.loss(mine, more=species.get("more", ()))
        # A figure points cannot give back is held in the tree's own wood.
        for figure, most in species.get("most", {}).items():
            v, w = Y.pooled(mine, figure)
            broken += max(float(Y.quantiles(v, w, 0.5) / most - 1 if len(v) else 1), 0)
        broken += L.over(mine, b.most) + b.short(mine)
        told[b.name] = told[b.name][0] + L.bare(mine, b.least), told[b.name][1]
    if broken:
        return FAR + broken, {}
    return float(np.mean([t[0] for t in told.values()])), {n: t[1] for n, t in told.items()}


def box(species, bands):
    """Every free number's name, low and high end: the rows, then the ages."""
    out = [(k, *v) for k, v in species["rows"].items()]
    return out + [(f"age {b.name}", *b.ages) for b in bands]


def point_of(names, x):
    v = {n: lo + (hi - lo) * float(u) for (n, lo, hi), u in zip(names, x)}
    rows = {n: round(u, 5) for n, u in v.items() if not n.startswith("age ")}
    return {"rows": rows, "ages": {n[4:]: round(u) for n, u in v.items() if n.startswith("age ")}}


def limited(species, bands, pool):
    """Every band's limits, read from today's preset and the fitted scans."""
    today = {"rows": {}, "ages": species["start_ages"]}
    trees = list(pool.map(tree_job, jobs_of(species, bands, today, L.TODAY)))
    for k, b in enumerate(bands):
        b.least = L.leafy(species, trees[k * len(L.TODAY) : (k + 1) * len(L.TODAY)])
        b.most = b.limits(species, trees[k * len(L.TODAY) : (k + 1) * len(L.TODAY)])
        b.least_height = b.floor(trees[k * len(L.TODAY) : (k + 1) * len(L.TODAY)])
    # A young top is a few metres long and counts coarsely: one limit for the species.
    top = max(b.most.get(L.PARTED, 0) for b in bands)
    for b in bands:
        b.most |= {L.PARTED: top} if L.PARTED in b.most else {}
        print(b.name, "at most", {n: round(v, 3) for n, v in b.most.items()}, "at least", b.least, "height", round(b.least_height, 1), flush=True)


def replay(search, x0, names, rounds):
    """A stopped climb's search as it stood: its draws hang only on its seed and
    its losses are in the log, so nothing is grown again."""
    for r in rounds:
        x = search.ask()
        if search.round == 0:
            x[0] = x0
        search.rng.integers(100, 10_000, len(SEARCH))
        search.tell(x, r["loss"])
        if point_of(names, np.clip(search.m, 0, 1)) != r["middle"]:
            sys.exit(f"round {r['round']} does not repeat: another start, box or seed")
    print("resumed after round", search.round, flush=True)


def climb(species, minutes, seed, since=None, resumed=False):
    bands = [Band(species, b) for b in species["bands"]]
    names = box(species, bands)
    start = json.load(open(species["start"]))["traits"]["form"]
    first = {**{k: start.get(k, 0.0) for k in species["rows"]}}
    first |= {f"age {n}": a for n, a in species["start_ages"].items()}
    if since:
        first |= since["rows"] | {f"age {n}": a for n, a in since["ages"].items()}
    x0 = [np.clip((first[n] - lo) / (hi - lo), 0, 1) for n, lo, hi in names]
    search = Search(x0, 0.1 if since else 0.2, seed, 16)
    path = f"{species['out_dir']}/climb-{seed}.jsonl"
    if resumed:
        replay(search, x0, names, [json.loads(r) for r in open(path)])
    log = open(path, "a" if resumed else "w")
    began, best = time.time(), (np.inf, None)
    with ProcessPoolExecutor(species.get("workers", 4)) as pool:
        limited(species, bands, pool)
        while time.time() - began < 60 * minutes:
            x = search.ask()
            if search.round == 0:
                x[0] = x0
            # New seeds each round, so that no row is fitted to one tree's luck.
            seeds = [int(s) for s in search.rng.integers(100, 10_000, len(SEARCH))]
            points = [point_of(names, v) for v in x]
            trees = list(pool.map(tree_job, [j for p in points for j in jobs_of(species, bands, p, seeds)]))
            each = len(bands) * len(seeds)
            losses = [score(species, bands, trees[k * each : (k + 1) * each], seeds)[0] for k in range(len(x))]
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
            got = score(species, bands, trees[k * 8 * len(bands) : (k + 1) * 8 * len(bands)], range(8))[0]
            print("proved", round(got, 3), p["ages"])
            best = min(best, (got, p), key=lambda b: b[0])
    if best[0] >= FAR:
        sys.exit(f"nothing written: every try breaks a limit, the nearest by {best[0] - FAR:.3f}")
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
        kept = [f for f in kept if f not in ALWAYS] + list(ALWAYS)
        json.dump(kept, open(f"{species['read']}/kept-{b.name}.json", "w"))


def table(species, sets):
    """Each set of rows grown at nine seeds nothing was chosen by, read as
    points, against the half it was fitted to and against the unseen half."""
    bands = [Band(species, b) for b in species["bands"]]
    with ProcessPoolExecutor(species.get("tracers", 2)) as pool:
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
        for n, t in ours.items():
            print(f"{n:10} " + "; ".join(f"{h} {np.round([x['held'][h] for x in t], 3)}" for h in t[0]["held"]))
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
        prove(species, [json.load(open(f)) for f in rest] or [started])
    elif what == "climb":
        since = json.load(open(rest[2])) if len(rest) > 2 else None
        climb(species, float(rest[0]), int(rest[1]), since, "resume" in rest[3:])
    else:
        sets = {"start": started}
        sets |= {n: json.load(open(f)) for n, f in (r.split("=") for r in rest)}
        table(species, sets)
