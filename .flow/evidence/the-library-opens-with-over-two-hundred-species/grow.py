"""Grow, measure and draw each family; appends one JSON line each to <out>/rows.jsonl.
  python3 -I grow.py <repo> <family dir> <out dir> <workers> [index ...]"""
import json
import os
import shutil
import subprocess as sp
import sys
import threading
import time
from concurrent.futures import ThreadPoolExecutor

repo, fam, out, workers = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4])
manifest = json.load(open(os.path.expanduser("~/Projects/telperion-species/all200_manifest.json")))
BUILT_IN = {97, 99, 101, 128, 129, 130, 134, 140, 168}
wanted = [int(a) for a in sys.argv[5:]] or [e["index"] for e in manifest if e["index"] not in BUILT_IN]
os.makedirs(out + "/m", exist_ok=True)
lock, env = threading.Lock(), dict(os.environ, RAYON_NUM_THREADS="3")
KEYS = ("height_m", "crown_width_m", "dbh_m", "leaf_area_m2", "crown_base_m")


def still(e, family, row):
    start, tall = time.time(), row.get("height_m") or 9
    # The 1.75 m figure stays in frame beside a shrub or a wide crown.
    # The meter refuses six species the still draws; two of those are wider than tall.
    fill = {177: .5, 180: .62}.get(e["index"]) or max(.42, tall / max(tall * 1.15, (row.get("crown_width_m") or tall) + 2.2, 2.6))
    r = sp.run([repo + "/target/ci/examples/headless", "--preset", "ordinary", "--seed", str(e["seed"]),
                "--family", family, "--out", f"{out}/s_{e['index']:03d}.png", "--size", "760x760", "--camera", json.dumps({"fill": fill})],
               capture_output=True, text=True, env=env, timeout=900)
    row["still_s"] = round(time.time() - start, 2)
    if r.returncode:
        row["error"] = r.stderr.strip()[-300:]
        return
    row["florets"] = int(r.stdout.split(" florets")[0].split()[-1])
    row["foliage"] = int(r.stdout.split(" foliage instances,")[0].split()[-1])


def measure(e, family, row):
    lines = f"{out}/m/{e['index']:03d}-{time.time_ns()}.jsonl"
    start = time.time()
    sp.run([repo + "/target/ci/examples/species_measure", "--case", f"s:oregon-white-oak:ordinary:{e['seed']}",
            "--family", family, "--output", lines], capture_output=True, text=True, env=env, timeout=900)
    row["measure_s"] = round(time.time() - start, 2)
    for line in open(lines):
        found = json.loads(line).get("metrics")
        for k in KEYS if found else ():
            v = found.get(k, {}).get("value")
            row[k] = None if v is None else round(v, 3)


def one(e):
    if shutil.disk_usage("/").free < 7e9:
        raise SystemExit("under 7 GB free")
    row = {"index": e["index"], "name": e["common_name"]}
    family = f"{fam}/s_{e['index']:03d}.json"
    try:
        measure(e, family, row)
        still(e, family, row)
    except Exception as x:
        row.setdefault("error", repr(x)[:300])
    with lock:
        open(out + "/rows.jsonl", "a").write(json.dumps(row) + "\n")
        print(json.dumps(row), flush=True)


with ThreadPoolExecutor(workers) as pool:
    list(pool.map(one, [e for e in manifest if e["index"] in wanted]))
