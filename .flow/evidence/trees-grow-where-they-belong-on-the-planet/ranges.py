"""Reads each species' edges off the climates of its real range, on half the
squares of a chessboard, and holds the rule against the other half.

    belong ask cells.csv cells-out.csv
    uv run --with pandas --no-project python ranges.py cells-truth.csv cells-out.csv edges|check
"""
import sys

import numpy as np
import pandas as pd

NAMES = {"beech": "European beech", "spruce": "Norway spruce", "pine": "Scots pine",
         "birch": "Silver birch", "oak": "Oregon white oak"}
truth, out = pd.read_csv(sys.argv[1]), pd.read_csv(sys.argv[2])
# Squares of 5 degrees, or 2 where the range is as small as the oak's.
side = np.where(truth.lon < -100, 2, 5)
fit = (np.floor(truth.lat / side) + np.floor(truth.lon / side)) % 2 == 0
weight = np.cos(np.radians(truth.lat))


def at(values, shares, weights):
    order = np.argsort(values)
    run = np.cumsum(weights[order]) / weights.sum()
    return [values[order][np.searchsorted(run, s)] for s in shares]


if sys.argv[3] == "edges":
    for key, name in NAMES.items():
        on = (truth[key] & fit).to_numpy()
        print(f"\n{name}: {on.sum()} squares of its range")
        for column in ("coldest", "warmest", "day degrees", "soil water"):
            v = at(out[column].to_numpy()[on], (0.01, 0.05, 0.5, 0.95, 0.99), weight.to_numpy()[on])
            print(f"  {column:12s}" + " ".join(f"{x:9.3f}" for x in v))
else:
    for key, name in NAMES.items():
        # Only where the tree could have come by itself: its own part of the world.
        world = (truth.lon < -100) if key == "oak" else (truth.lon > -100)
        if key in ("beech", "spruce"):
            world &= truth.lon < 60
        for label, half in (("squares used", fit), ("squares not used", ~fit)):
            on = world & half
            real, said = truth[key][on], out[name + " suits"][on] > 0.1
            w = weight[on]
            found = (w * (real & said)).sum() / (w * real).sum()
            spared = (w * (~real & ~said)).sum() / (w * ~real).sum()
            print(f"{name:18s} {label:17s} grows there and rule agrees {found:5.0%}   absent and rule agrees {spared:5.0%}   n {on.sum()}")
