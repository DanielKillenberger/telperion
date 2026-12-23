"""Draws and measures trees for the benchmark and for the gate's own sheets.

  python3 -I draw.py <repo> <plan.json> <out dir> [item ...]

A plan is a list of items: {"item", "families": [f0, f1, f2], "seeds": [s0, s1, s2],
"portrait_family"?}, each family a wire object (one a seed; a single one serves all three).
A plan may be gzipped.
Per item it writes in <out>/<item>/:
  whole.jpg  four whole trees: seed 0 from the front and from its side, seeds 1 and 2,
             all at one scale, with a 1.75 m figure in three of them (1,528 px)
  close.jpg  seed 0: the crown at its middle, a shoot at arm's length, one leaf or
             leaf unit alone, the foot of the trunk (1,528 px)
  card.jpg   what a visitor of the library sees first (the Studio's own portrait, 512 px)
  numbers.json  the metrics of every seed and what the family's rows say
On the desk the graphics card is held for ten items at a time. A machine without telperion-heavy
(the MacBook) draws two items side by side. Without ImageMagick the stills stay in <item>/raw,
and the same command on a machine that has it puts the sheets together.
"""
import gzip, json, os, shlex, shutil, subprocess as sp, sys, time
from concurrent.futures import ThreadPoolExecutor

repo, plan, out = sys.argv[1:4]
plan = json.load(gzip.open(plan) if plan.endswith(".gz") else open(plan))
for e in plan:
    e["families"] = (e["families"] * 3)[:3]
wanted = set(sys.argv[4:])
BIN = repo + "/target/ci/examples/"
HEAVY = ["telperion-heavy", "3", "--threads", "3", "--", "flock", "-o", "/tmp/telperion-gpu.lock"] if shutil.which("telperion-heavy") else []
ENV = dict(os.environ, RAYON_NUM_THREADS="3")


def drawn(raw):
    """What the painter said about an item whose stills all exist, else None."""
    try:
        return json.load(open(raw + "/said.json"))
    except FileNotFoundError:
        return None


def measure(folder, n, family, seed):
    lines = f"{folder}/m{n}.jsonl"
    if drawn(folder) is None:
        if os.path.exists(lines):
            os.remove(lines)
        sp.run([BIN + "species_measure", "--case", f"s:oregon-white-oak:ordinary:{seed}", "--family", family, "--output", lines],
               capture_output=True, text=True, env=ENV, timeout=900)
    for line in open(lines):
        found = json.loads(line).get("metrics")
        if found:
            return found
    return None


def value(m, key, part="value"):
    return (m or {}).get(key, {}).get(part)


def stills(items):
    """Draws the stills of all these items and returns the floret count of each. On the desk memory is
    claimed first and the card taken inside it, so nobody holds the card while waiting for room.
    When one still fails the items are drawn one by one, and the bad one gives None."""
    if not HEAVY and len(items) > 1:
        with ThreadPoolExecutor(2) as pool:
            return [x for got in pool.map(lambda jobs: stills([jobs]), items) for x in got]
    jobs = sum(items, [])
    script = " && ".join(" ".join(shlex.quote(a) for a in [
        BIN + "headless", "--preset", "ordinary", "--seed", str(seed), "--family", family, "--out", path,
        "--size", "760x760", "--camera", json.dumps(camera), *more]) for path, family, seed, camera, more in jobs)
    r = sp.run([*HEAVY, "sh", "-c", script], capture_output=True, text=True, timeout=7200)
    if r.returncode and len(items) > 1:
        return sum((stills([one]) for one in items), [])
    if r.returncode:
        print("FAILED", jobs[0][1], r.stderr.strip()[-300:], flush=True)
        return [None]
    return [int(l.split(" florets")[0].split()[-1]) for l in r.stdout.split("\n") if " florets" in l][::8]


def prepare(e):
    """Measures an item and says which stills it needs."""
    folder = f"{out}/{e['item']}"
    raw = folder + "/raw"
    os.makedirs(raw, exist_ok=True)
    paths = []
    for n, family in enumerate(e["families"]):
        paths.append(f"{raw}/f{n}.json")
        json.dump(family, open(paths[-1], "w"))
    seeds = e["seeds"]
    with ThreadPoolExecutor(3) as pool:
        metrics = list(pool.map(lambda n: measure(raw, n, paths[n], seeds[n]), range(3)))
    tall = [value(m, "height_m") or 9 for m in metrics]
    wide = [value(m, "crown_width_m") or t for m, t in zip(metrics, tall)]
    # One scale for the four whole trees, the 1.75 m figure in frame beside a small one.
    frame = max(max(t * 1.12, w * 1.05 + 1.5, 2.4) for t, w in zip(tall, wide))
    fill = lambda n: min(20, max(.2, tall[n] / frame))
    foot = {"distance": max(1.6, min(9, tall[0] * .3)), "targetHeight": min(.5, .6 / tall[0] if tall[0] > 6 else .12), "elevation": 6}
    shots = [(0, {"fill": fill(0)}, []), (0, {"fill": fill(0), "azimuth": 205}, ["--no-figure"]), (1, {"fill": fill(1)}, []), (2, {"fill": fill(2)}, []),
             (0, {"fill": 2.6, "targetHeight": .7, "elevation": 4}, ["--no-figure"]),
             (0, {"fill": max(3, min(20, tall[0] / .9)), "targetHeight": .72, "elevation": 4}, ["--no-figure"]),
             (0, {}, ["--view", "leaf", "--no-figure"]), (0, foot, ["--no-figure"])]
    return metrics, [(f"{raw}/t{k}.png", paths[n], seeds[n], camera, more) for k, (n, camera, more) in enumerate(shots)]


def finish(e, metrics, said):
    folder = f"{out}/{e['item']}"
    for name, tiles in (("whole", "0123"), ("close", "4567")):
        sp.run(["magick", "montage", *[f"{folder}/raw/t{k}.png" for k in tiles], "-tile", "2x2", "-geometry", "760x760+2+2", "-background", "black",
                "-quality", "88", f"{folder}/{name}.jpg"], check=True)
    f = e["families"][0]
    keys = ("height_m", "crown_width_m", "crown_base_m", "dbh_m", "leaf_area_m2", "crown_width_height_ratio")
    numbers = {"seeds": [{k: value(m, k) for k in keys} | {"stems": value(m, "dbh_m", "stems"), "leaf_length_m": value(m, "foliage_length_m", "median"),
                          "leaf_width_m": value(m, "foliage_width_m", "median"), "unit": (m or {}).get("foliage_unit"), "leaves": value(m, "retained_instances")} for m in metrics],
               "florets": said, "leaflets": f["canopy"]["leafletCount"], "age": f["age"], "display_phase": f["bloom"]["displayPhase"], "budburst": f["bloom"]["budburst"],
               "leaf_rgb": [f["material"]["leafFront" + c] for c in ("Red", "Green", "Blue")], "flare": f["surface"]["flareRadius"]}
    json.dump(numbers, open(folder + "/numbers.json", "w"), indent=1)
    print(e["item"], "florets", said, flush=True)


todo = [e for e in plan if (e["item"] in wanted if wanted else not os.path.exists(f"{out}/{e['item']}/numbers.json"))]
for e in todo if wanted else []:  # named items are drawn afresh
    if os.path.exists(f"{out}/{e['item']}/raw/said.json"):
        os.remove(f"{out}/{e['item']}/raw/said.json")
HOLD = 10  # items a hold of the card: about three minutes, so that others get in between
for at in range(0, len(todo), HOLD):
    start, ready, jobs = time.time(), [], []
    for e in todo[at:at + HOLD]:
        try:
            metrics, more = prepare(e)
            ready.append((e, metrics))
            jobs.append(more)
        except Exception as x:
            print(e["item"], "FAILED", repr(x)[:300], flush=True)
    new = [n for n, (e, _) in enumerate(ready) if drawn(f"{out}/{e['item']}/raw") is None]
    for n, said in zip(new, stills([jobs[n] for n in new]) if new else []):
        if said is not None:
            json.dump(said, open(f"{out}/{ready[n][0]['item']}/raw/said.json", "w"))
    for e, metrics in ready if shutil.which("magick") else []:
        said = drawn(f"{out}/{e['item']}/raw")
        if said is not None:
            finish(e, metrics, said)
    print(f"{len(ready)} items in {time.time() - start:.0f} s, waiting for the card included", flush=True)
