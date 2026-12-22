"""Draws the maps and the mountain profile from the numbers `belong` writes.

    uv run --with matplotlib --no-project python figures.py planet raw/planet.bin planet.png
    uv run --with matplotlib --no-project python figures.py line raw/line.bin mountain.png KILOMETRES
"""
import sys

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt
import numpy as np
from matplotlib.patches import Patch

INK, QUIET = "#191919", "#666666"
# Kept apart for colour-blind readers too: worst pair 12.5 (protan), 22.4 (full colour).
TREES = {
    "European beech": "#2bc175",
    "Norway spruce": "#19106f",
    "Scots pine": "#c55d0b",
    "Silver birch": "#cbfa4f",
    "Oregon white oak": "#6f1f10",
    "Japanese maple": "#b40686",
    "Date palm": "#7794f8",
}
BARE = {
    "snow": ("#ffffff", "Snow all year"),
    "cold": ("#c9cdd2", "Too cold for any tree"),
    "dry": ("#efe3c4", "Too dry for any tree"),
    "gap": ("#a3978a", "Trees could grow, none of ours fits"),
}
plt.rcParams.update({
    "font.family": "DejaVu Sans", "font.size": 11, "text.color": INK,
    "axes.edgecolor": "#bbbbbb", "axes.labelcolor": QUIET, "xtick.color": QUIET, "ytick.color": QUIET,
})


def rgb(hex_):
    return np.array([int(hex_[i:i + 2], 16) / 255 for i in (1, 3, 5)])


def load(path):
    with open(path, "rb") as f:
        wide, high, names = f.readline().decode().rstrip("\n").split(" ", 2)
        names = names.split(",")
        data = np.frombuffer(f.read(), "<f4").reshape(len(names), int(high), int(wide))
    return dict(zip(names, data))


def bare(d):
    """Why no tree stands at a place, worst reason last."""
    out = np.full(d["cover"].shape, "gap", dtype=object)
    out[d["water"] < 0.2] = "dry"
    out[d["season"] < 6.4] = "cold"
    out[d["white"] > 0.925] = "snow"
    return out


def paint(d):
    """The commonest tree's colour, paler where trees stand thinly."""
    names = list(TREES)
    parts = np.stack([d[n] for n in names])
    first = parts.argmax(0)
    colours = np.array([rgb(TREES[n]) for n in names])[first]
    reasons = bare(d)
    ground = np.zeros(colours.shape)
    for key, (hex_, _) in BARE.items():
        ground[reasons == key] = rgb(hex_)
    # A thin wood stands on what the ground would otherwise be: dry ground, seen from above.
    ground[(d["cover"] > 0.02) & (reasons == "gap")] = rgb(BARE["dry"][0])
    share = np.clip(d["cover"] / 0.6, 0, 1)
    share = np.where(d["cover"] > 0.02, 0.35 + 0.65 * share, 0)[..., None]
    return colours * share + ground * (1 - share)


def shade(height, step_x, step_y, strength):
    down, right = np.gradient(height)
    lit = -(right / step_x) * 0.7 + (down / step_y) * 0.7
    return np.clip(1 + strength * lit, 0.72, 1.12)[..., None]


def mollweide(picture):
    """A whole-planet picture redrawn so that equal areas look equal."""
    high, wide = picture.shape[:2]
    H, W = 900, 1800
    y, x = np.mgrid[1:-1:H * 1j, 1:-1:W * 1j]
    theta = np.arcsin(y)
    lat = np.arcsin(np.clip((2 * theta + np.sin(2 * theta)) / np.pi, -1, 1))
    lon = x / np.maximum(np.cos(theta), 1e-6)
    inside = np.abs(lon) <= 1
    row = np.clip(((0.5 - lat / np.pi) * high).astype(int), 0, high - 1)
    col = np.clip(((lon + 1) / 2 * wide).astype(int), 0, wide - 1)
    out = picture[row, col]
    out[~inside] = 1.0
    return out


def key(fig, names, reasons, y=0.0, columns=4):
    marks = [Patch(facecolor=TREES[n], edgecolor="#888888", linewidth=0.5, label=n) for n in names]
    marks += [Patch(facecolor=BARE[r][0], edgecolor="#888888", linewidth=0.5, label=BARE[r][1]) for r in reasons]
    fig.legend(handles=marks, loc="lower center", ncol=columns, frameon=False, bbox_to_anchor=(0.5, y), fontsize=11)


def planet(source, target):
    d = load(source)
    high, wide = d["height"].shape
    picture = np.clip(paint(d) * shade(d["height"], 1, 1, 0.00016), 0, 1)
    fig = plt.figure(figsize=(14, 8.6), dpi=110)
    ax = fig.add_axes([0.05, 0.15, 0.9, 0.75])
    ax.imshow(mollweide(picture), extent=[-2, 2, -1, 1], interpolation="nearest")
    for lat in range(-60, 61, 30):
        t = np.radians(lat)
        a = t
        for _ in range(30):
            a -= (2 * a + np.sin(2 * a) - np.pi * np.sin(t)) / (2 + 2 * np.cos(2 * a) + 1e-9)
        reach = 2 * np.cos(a)
        ax.plot([-reach, reach], [np.sin(a)] * 2, color=INK, lw=0.5, alpha=0.35)
        name = "Equator" if lat == 0 else f"{abs(lat)}° {'north' if lat > 0 else 'south'}"
        ax.text(-reach - 0.03, np.sin(a), name, ha="right", va="center", fontsize=10, color=QUIET)
    ax.set_xlim(-2.32, 2.05)
    ax.axis("off")
    fig.text(0.05, 0.945, "The commonest tree at each place on the planet", fontsize=18, weight="bold")
    fig.text(0.05, 0.91, "Paler colours: trees stand further apart.", fontsize=12, color=QUIET)
    key(fig, list(TREES), list(BARE), y=0.015)
    fig.savefig(target)


def line(source, target, kilometres):
    d = {k: v[0] for k, v in load(source).items()}
    x = np.linspace(0, float(kilometres), d["height"].size)
    h = d["height"]
    fig = plt.figure(figsize=(14, 7.6), dpi=110)
    ax = fig.add_axes([0.065, 0.2, 0.91, 0.66])
    low = min(h.min() - 150, 0)
    ax.fill_between(x, low, h, color="#e4e2de", lw=0)
    names = [n for n in TREES if (d[n] * d["cover"]).max() > 0.02]
    top = h.copy()
    full = 0.16 * (h.max() - low)
    for n in names:
        rise = d["cover"] * d[n] * full
        ax.fill_between(x, top, top + rise, color=TREES[n], lw=0)
        top = top + rise
    reasons = bare({k: v[None] for k, v in d.items()})[0]
    none = d["cover"] < 0.02
    for r, (hex_, _) in BARE.items():
        on = none & (reasons == r)
        ax.fill_between(x, h, h + 0.014 * (h.max() - low), where=on, color=hex_, edgecolor="#999999", lw=0.4)
    ax.plot(x, h, color=INK, lw=1)
    ax.set_xlim(x[0], x[-1])
    ax.set_ylim(low, h.max() + 1.35 * full)
    ax.set_xlabel("Distance along the way, km")
    ax.set_ylabel("Height, m")
    for side in ("top", "right"):
        ax.spines[side].set_visible(False)
    fig.text(0.065, 0.945, "The trees on the way up one mountain", fontsize=18, weight="bold")
    fig.text(0.065, 0.905, "The coloured band above the ground is the forest: the thicker, the more ground lies under crowns.",
             fontsize=12, color=QUIET)
    key(fig, names, [r for r in BARE if (none & (reasons == r)).any()], y=0.015)
    fig.savefig(target)


if __name__ == "__main__":
    {"planet": planet, "line": line}[sys.argv[1]](*sys.argv[2:])
