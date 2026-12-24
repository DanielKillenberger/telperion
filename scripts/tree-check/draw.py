"""Draws and measures the trees of a run (README.md).

  python3 -I draw.py <run> [item ...]     items already drawn are skipped unless named

Per tree of <run>/trees.json it writes in <run>/drawn/<item>/:
  whole.jpg     specimen 1 from two sides, specimens 2 and 3, at one scale with a 1.75 m figure
  close.jpg     specimen 1: middle of the crown, shoots, one foliage unit, foot of the trunk
  numbers.json  the metrics of every specimen and what the family's rows say
Needs ImageMagick and target/ci/examples/{headless,species_measure}
(`cargo build --profile ci --examples`). It queues each tree where telperion-heavy is
installed; for many trees wait once, with `telperion-heavy 4 --share --minutes 30 -- python3 -I draw.py <run>`.
Another machine, such as a MacBook, draws directly. card.mjs draws the library card.
"""

import json
import os
import shlex
import shutil
import subprocess as sp
import sys

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
BIN = REPO + "/target/ci/examples/"
# Inside a job of the queue, which sets TELPERION_CARD, nothing queues again.
QUEUE = None if os.environ.get("TELPERION_CARD") else shutil.which("telperion-heavy")
CROWN = {"fill": 2.6, "targetHeight": 0.7, "elevation": 4}


def queued(script, *size):
    """Runs a shell script in the desk's queue, where there is one."""
    heavy = [QUEUE, *size, "--threads", "3", "--"] if QUEUE else []
    env = dict(os.environ, RAYON_NUM_THREADS="3")
    return sp.run([*heavy, "sh", "-c", script], capture_output=True, text=True, env=env, timeout=3600)


def measure(raw, seeds):
    """The metrics of each specimen; none where the measuring tool refuses it."""
    lines = [f"{raw}/m{n}.jsonl" for n in range(3)]
    for path in filter(os.path.exists, lines):
        os.remove(path)
    queued(
        "; ".join(
            shlex.join(
                [
                    BIN + "species_measure",
                    "--case",
                    f"s:oregon-white-oak:ordinary:{seed}",
                    "--family",
                    f"{raw}/f{n}.json",
                    "--output",
                    lines[n],
                ]
            )
            for n, seed in enumerate(seeds)
        ),
        "4",
    )
    out = []
    for path in lines:
        with open(path) as f:
            out.append(next(filter(None, (json.loads(line).get("metrics") for line in f)), {}))
    return out


def shots(metrics):
    """(specimen, camera, further arguments) of the eight stills."""
    tall = [value(m, "height_m") or 9 for m in metrics]
    wide = [value(m, "crown_width_m") or t for m, t in zip(metrics, tall)]
    # One scale for the four whole trees, the 1.75 m figure in frame beside a small one.
    frame = max(max(t * 1.12, w * 1.05 + 1.5, 2.4) for t, w in zip(tall, wide))
    whole = [{"fill": min(20, max(0.2, t / frame))} for t in tall]
    shoot = {"fill": max(3, min(20, tall[0] / 0.9)), "targetHeight": 0.72, "elevation": 4}
    low = min(0.5, 0.6 / tall[0] if tall[0] > 6 else 0.12)
    foot = {"distance": max(1.6, min(9, tall[0] * 0.3)), "targetHeight": low, "elevation": 6}
    bare = ["--no-figure"]
    return [
        (0, whole[0], []),
        (0, whole[0] | {"azimuth": 205}, bare),
        (1, whole[1], []),
        (2, whole[2], []),
        (0, CROWN, bare),
        (0, shoot, bare),
        (0, {}, ["--view", "leaf", *bare]),
        (0, foot, bare),
    ]


def still(raw, n, seed, name, camera, more=()):
    """The command that draws specimen `n` of the families in `raw` to <raw>/<name>.png."""
    command = [BIN + "headless", "--preset", "ordinary", "--seed", str(seed), "--family", f"{raw}/f{n}.json"]
    command += ["--out", f"{raw}/{name}.png", "--size", "760x760", "--camera", json.dumps(camera), *more]
    return shlex.join(command)


def drawn(commands):
    """Runs the commands as one job on the shared card and returns what they print."""
    ran = queued(" && ".join(commands), "3", "--share")
    if ran.returncode:
        raise RuntimeError(ran.stderr.strip()[-300:])
    return ran.stdout


def stills(raw, seeds, metrics):
    """Draws the eight stills and returns specimen 1's count of florets."""
    said = drawn(
        still(raw, n, seeds[n], f"t{k}", camera, more) for k, (n, camera, more) in enumerate(shots(metrics))
    )
    line = next(line for line in said.split("\n") if " florets" in line)
    return int(line.split(" florets")[0].split()[-1])


def value(metrics, key, part="value"):
    return metrics.get(key, {}).get(part)


def specimen(m):
    keys = ("height_m", "crown_width_m", "crown_base_m", "dbh_m", "leaf_area_m2")
    return {k: value(m, k) for k in keys} | {
        "stems": value(m, "dbh_m", "stems"),
        "leaves": value(m, "retained_instances"),
        "leaf_length_m": value(m, "foliage_length_m", "median"),
    }


def draw(folder, tree):
    raw = folder + "/raw"
    os.makedirs(raw, exist_ok=True)
    families = (tree["families"] * 3)[:3]
    for n, family in enumerate(families):
        with open(f"{raw}/f{n}.json", "w") as f:
            json.dump(family, f)
    metrics = measure(raw, tree["seeds"])
    florets = stills(raw, tree["seeds"], metrics)
    for name, tiles in (("whole", "0123"), ("close", "4567")):
        sp.run(
            [
                "magick",
                "montage",
                *(f"{raw}/t{k}.png" for k in tiles),
                "-tile",
                "2x2",
                "-geometry",
                "760x760+2+2",
                "-background",
                "black",
                "-quality",
                "88",
                f"{folder}/{name}.jpg",
            ],
            check=True,
        )
    first = families[0]
    numbers = {
        "seeds": [specimen(m) for m in metrics],
        "florets": florets,
        "leaflets": first["canopy"]["leafletCount"],
        "display_phase": first["bloom"]["displayPhase"],
        "basal_shoots": max(
            f["traits"]["form"][row] for f in families for row in ("basalBudRelease", "basitony")
        ),
    }
    with open(folder + "/numbers.json", "w") as f:
        json.dump(numbers, f, indent=1)


def main(run, *wanted):
    with open(run + "/trees.json") as f:
        trees = json.load(f)
    for tree in trees:
        item, folder = tree["item"], f"{run}/drawn/{tree['item']}"
        if item in wanted or not wanted and not os.path.exists(folder + "/numbers.json"):
            try:
                draw(folder, tree)
                print(item, "drawn", flush=True)
            except (RuntimeError, OSError, StopIteration, sp.SubprocessError) as error:
                print(item, "FAILED", repr(error)[:400], flush=True)


if __name__ == "__main__":
    main(*sys.argv[1:])
