"""How far one tree stands from another: python3 distance.py HAND.json TREE.json...

Each file is a `metrics.json` of tune, or anything with its `mean`: every metric as the mean of
the three seeds. The metrics are those `docs/tuning-search.md` lists, each on a scale of its own:
- sizes and amounts: the doublings between the two, so 1 is twice or half;
- shares of the height: their difference over 0.25;
- angles: their difference over 30 degrees.
No metric counts more than 2. The outline is the mean of its ten height bands, each the
difference of the crown's width there as a share of the height, over 0.25, at most 2. The distance
is the mean of the two parts: the mean over the metrics, and the outline.
"""
import json
import math
import sys

SIZES = ("height_m", "crown_width_m", "crown_width_height_ratio", "dbh_m", "equal_stems", "equal_stems.foot",
         "leaf_area_m2", "branch_count", "twig_count", "foliage_length_m.median", "foliage_width_m.median")
SHARES = ("crown_open_share", "crown_widest_share", "equal_stems.from")
ANGLES = ("equal_stems.lean_deg", "leaf_hang_deg")
MOST = 2.0


def terms(a, b):
    out = {}
    for name in SIZES:
        x, y = a.get(name) or 0, b.get(name) or 0
        out[name] = 0.0 if x == y else abs(math.log2(x / y)) if x > 0 and y > 0 else MOST
    # The lowest leaf stands at the ground in some trees, so it is read as a share of the height.
    out["crown_base"] = abs(a["crown_base_m"] / a["height_m"] - b["crown_base_m"] / b["height_m"]) / 0.25
    for name in SHARES:
        out[name] = abs(a[name] - b[name]) / 0.25
    for name in ANGLES:
        out[name] = abs((a.get(name) or 0) - (b.get(name) or 0)) / 30
    return {k: min(MOST, v) for k, v in out.items()}


def outline(a, b):
    return sum(min(MOST, abs(a[f"crown_profile.{i}"] - b[f"crown_profile.{i}"]) / 0.25) for i in range(10)) / 10


def distance(a, b):
    """The whole, the metrics' part, the outline's part."""
    apart = terms(a, b)
    metrics, line = sum(apart.values()) / len(apart), outline(a, b)
    return (metrics + line) / 2, metrics, line


def read(path):
    with open(path) as f:
        return json.load(f)["mean"]


if __name__ == "__main__":
    hand = read(sys.argv[1])
    for path in sys.argv[2:]:
        tree = read(path)
        print(path, "distance %.3f, metrics %.3f, outline %.3f" % distance(tree, hand))
        print("  ", ", ".join(f"{k} {v:.2f}" for k, v in terms(tree, hand).items()))
