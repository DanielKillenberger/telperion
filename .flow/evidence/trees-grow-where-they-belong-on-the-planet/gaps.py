"""Where trees could grow and none of ours fits, by climate, and which wild trees
of the local library live in nearly that climate where they are native.

    uv run --with matplotlib --with pillow --no-project python -B gaps.py raw/planet.bin library-cells.npz [RAIN_CAP]

A place suits a tree when at least one in twenty of its native sightings has nearly
that climate: coldest and warmest month within 2 C, rain within a third. RAIN_CAP
counts all rain above it as the same: past that, wet is wet.
"""
import sys

import numpy as np

import figures

d = figures.load(sys.argv[1])
cells = np.load(sys.argv[2])
cap = float(sys.argv[3]) if len(sys.argv) > 3 else 1e9
high, wide = d["height"].shape
lat = np.radians(90 - (np.arange(high) + 0.5) * 180 / high)
w = np.repeat(np.cos(lat)[:, None], wide, 1)
w /= w.sum()
gap = (figures.bare(d) == "gap") & (d["cover"] < 0.1)
cold, warm, rain, water = d["coldest"], d["warmest"], d["rain"], d["water"]
classes = {
    "winterless and wet": (cold >= 9) & (water >= 0.6),
    "winterless and half dry": (cold >= 9) & (water < 0.6),
    "mild winters, wet": (cold >= 5) & (cold < 9) & (water >= 0.6),
    "mild winters, half dry": (cold >= 5) & (cold < 9) & (water < 0.6),
    "cool and half dry": (cold >= -5) & (cold < 5),
    "cold winters": cold < -5,
}


def home(name):
    """The places of the gap where this tree has company of its own kind."""
    coldest, warmest, wet = cells[name]
    wet = np.log(np.clip(wet, 1, cap))
    here = cold[gap], warm[gap], np.log(np.clip(rain[gap], 1, cap))
    like = np.zeros(here[0].size)
    for c, v, r in zip(coldest, warmest, wet):
        like += (abs(here[0] - c) < 2) & (abs(here[1] - v) < 2) & (abs(here[2] - r) < np.log(4 / 3))
    out = np.zeros_like(gap)
    out[gap] = like / coldest.size >= 0.05
    return out


at = {name: home(name) for name in cells.files}
whole = w[gap].sum()
print(f"none of ours fits on {100 * whole:.1f}% of the planet")
for name, climate in classes.items():
    k = gap & climate
    part = w[k].sum()
    rank = sorted(((w[k & at[s]].sum() / part, s) for s in at), reverse=True)
    print(f"{name}, {100 * part:.1f}%:", "; ".join(f"{s} {100 * p:.0f}%" for p, s in rank[:10] if p > 0.02))
any_ = np.logical_or.reduce(list(at.values()))
print(f"some library tree fits on {100 * w[gap & any_].sum() / whole:.0f}% of that")
left = gap.copy()
for k in range(8):
    p, s = max((w[left & at[s]].sum(), s) for s in at)
    left &= ~at[s]
    print(k + 1, s, f"+{100 * p / whole:.0f}%, left {100 * w[left].sum() / whole:.0f}%")
