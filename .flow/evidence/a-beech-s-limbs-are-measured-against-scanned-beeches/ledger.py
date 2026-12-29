"""A tree's yearly carbon, from an engine with `ledger.diff` applied.

Build `beech_wood.rs` as an example in a clone with the patch, then:

  ledger.py <beech_wood> <sets.json> <age> [out folder]

sets.json: name -> {"preset", "form", "wood", "env"}, all optional: rows of
`/traits/form` and `/traits/wood`, and TRY_TOP for the wood's height. Each is
grown on three seeds, four trees at once. Every figure is the mean of the five
years up to an age and the median of the seeds. A square metre is one of the
tree's own ground: the outline of its crown, by its longest reach in each of 24
directions.
"""
import json
import os
import pathlib
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from statistics import mean, median

SEEDS = [4, 304, 604]
AGES = [40, 60, 80, 100, 120]
LEAF_C, COARSE = 0.03, 0.3  # the beech's lmaC and coarseRootRatio


def grow(job):
    binary, out, name, rows, seed, age = job
    here = out / f"{name}-{seed}"
    book, text = here.with_suffix(".jsonl"), here.with_suffix(".json")
    traits = {k: rows.get(k, {}) for k in ("form", "wood")}
    text.write_text(json.dumps({"traits": traits}))
    book.unlink(missing_ok=True)
    env = os.environ | {"TRY_BOOKS": str(book)} | {k: str(v) for k, v in rows.get("env", {}).items()}
    preset = rows.get("preset", "european-beech")
    subprocess.run([binary, preset, str(text), str(seed), str(age), "--out", str(here)],
                   check=True, capture_output=True, env=env)
    return name, [json.loads(line) for line in book.open()]


def figures(b):
    gross, _, growth, built, thrown, _, _ = b["flows"]
    stem, branch = b["laid"][0], b["laid"][1] + b["fine_new"]
    each = 1000 / b["ground"]
    return {
        "height, m": b["h"],
        "own ground, m2": b["ground"],
        "leaf area a tree, m2": b["area"],
        "leaf area a m2": b["area"] / b["ground"],
        "gross a tree, kgC": gross,
        "gross, gC/m2": gross * each,
        "gross, gC a m2 of leaf": 1000 * gross / b["area"],
        "leaf respiration": b["leaf_resp"] * each,
        "wood upkeep": sum(b["sap"]) * each,
        "fine root upkeep": b["root_resp"] * each,
        "growth respiration": growth * each,
        "thrown away": thrown * each,
        "net, gC/m2": built * each,
        "net over gross": built / gross,
        "to leaves": b["leaf_new"] * LEAF_C * each,
        "to stem": stem * each,
        "to branches": branch * each,
        "to wood with coarse roots": (1 + COARSE) * (stem + branch) * each,
        "branches in the wood": b["stock"][1] / sum(b["stock"]),
        "wood above ground a tree, kgC": sum(b["stock"]),
    }


def main():
    binary, sets, age = sys.argv[1], json.load(open(sys.argv[2])), int(sys.argv[3])
    out = pathlib.Path(sys.argv[4] if len(sys.argv) > 4 else "/tmp/ledger")
    out.mkdir(exist_ok=True)
    jobs = [(binary, out, n, r, s, age) for n, r in sets.items() for s in SEEDS]
    trees = {}
    with ThreadPoolExecutor(4) as pool:
        for name, years in pool.map(grow, jobs):
            trees.setdefault(name, []).append([figures(y) for y in years])
    ages = [a for a in AGES if a <= age]
    for name, seeds in trees.items():
        print(f"\n{name:32}" + "".join(f"{a:>9}" for a in ages))
        for key in seeds[0][0]:
            at = [median(mean(y[key] for y in s[a - 5:a]) for s in seeds) for a in ages]
            print(f"{key:32}" + "".join(f"{v:9.3g}" for v in at))


if __name__ == "__main__":
    main()
