#!/usr/bin/env python3
"""R15: how long a `tune patch` takes, measured from outside the process.

  python3 timings.py <tune binary> <empty root directory>

For each age it starts a session of the baseline preset at seeds 1, 2, 3,
then runs ten metrics-only patches and ten default patches (metrics and the
contact sheet), each of a different value so no run repeats another. It
prints, per age, the build time the generator reported for each seed of the
last patch, and the median and the worst wall time of each kind of patch.
"""
import json
import statistics
import subprocess
import sys
import time

tune, root = sys.argv[1], sys.argv[2]
ROW = "/traits/form/apicalControl"


def run(*args):
    start = time.perf_counter()
    done = subprocess.run([tune, "--root", root, *args], capture_output=True, text=True)
    seconds = time.perf_counter() - start
    reply = json.loads(done.stdout)
    assert done.returncode == 0, reply
    return seconds, reply


def spread(seconds):
    return {"median_s": round(statistics.median(seconds), 3), "worst_s": round(max(seconds), 3)}


out = {}
for age in (12, 25, 40):
    session = f"age{age}"
    brief = f"{root}/brief-{age}.json"
    with open(brief, "w") as f:
        json.dump({"seeds": [1, 2, 3], "age": age}, f)
    run("init", session, "--brief", brief)
    measured, drawn = [], []
    for i in range(10):
        value = round(0.60 + 0.01 * i, 3)
        measured.append(run("patch", session, "--set", f"{ROW}={value}", "--metrics-only")[0])
        seconds, reply = run("patch", session, "--set", f"{ROW}={value + 0.005}")
        drawn.append(seconds)
    with open(f"{root}/.tune/{session}/iter/{reply['iter']}/metrics.json") as f:
        seeds = json.load(f)["seeds"]
    out[age] = {
        "build_ms": [round(seeds[seed]["build_ms"], 1) for seed in seeds],
        "nodes": round(reply["metrics"]["nodes"]),
        "metrics_only": spread(measured),
        "default": spread(drawn),
    }
    print(age, json.dumps(out[age]))
with open(f"{root}/timings.json", "w") as f:
    json.dump(out, f, indent=1)
