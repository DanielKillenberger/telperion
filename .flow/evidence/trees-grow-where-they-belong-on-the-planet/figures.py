"""Draws the maps and the mountain profile from the numbers `belong` writes.

    uv run --with matplotlib --with pillow --no-project python figures.py planet raw/planet.bin planet.png
    ... climate raw/planet.bin climate.png
    ... range raw/range.bin SOUTH NORTH WEST EAST mountain-range.png
    ... square raw/square-kilometre-2.csv raw/square-ground.bin square-kilometre.png
    ... square raw/tree-line-2.csv raw/tree-line-ground.bin tree-line.png "A square kilometre at the tree line"
    ... line raw/line.bin KILOMETRES mountain.png
"""
import csv
import sys

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt
import numpy as np
from matplotlib.colors import BoundaryNorm, LinearSegmentedColormap
from matplotlib.collections import PatchCollection
from matplotlib.lines import Line2D
from matplotlib.patches import Circle, Patch
from PIL import Image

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


def save(fig, target):
    """A small file of 256 colours, the ones of the key among them unchanged."""
    fig.savefig(target)
    plt.close(fig)
    full = Image.open(target).convert("RGB")
    ours = [round(255 * c) for h in [*TREES.values(), *(b[0] for b in BARE.values())] for c in rgb(h)]
    found = full.quantize(256 - len(ours) // 3).getpalette()[: 768 - len(ours)]
    palette = Image.new("P", (1, 1))
    palette.putpalette(ours + found)
    full.quantize(palette=palette, dither=Image.Dither.NONE).save(target, optimize=True)


def title(fig, name, below, x=0.05):
    """The heading, a fixed way below the upper edge whatever the picture's height."""
    high = fig.get_figheight()
    fig.text(x, 1 - 0.42 / high, name, fontsize=18, weight="bold")
    fig.text(x, 1 - 0.72 / high, below, fontsize=12, color=QUIET)


def boxed(field, n):
    """The mean over n by n points around each."""
    k = np.ones(n) / n
    wide = np.pad(field, n // 2, mode="edge")
    wide = np.apply_along_axis(np.convolve, 0, wide, k, "valid")
    return np.apply_along_axis(np.convolve, 1, wide, k, "valid")


def key(fig, names, reasons, y=0.0, columns=4):
    marks = [Patch(facecolor=TREES[n], edgecolor="#888888", linewidth=0.5, label=n) for n in names]
    marks += [Patch(facecolor=BARE[r][0], edgecolor="#888888", linewidth=0.5, label=BARE[r][1]) for r in reasons]
    fig.legend(handles=marks, loc="lower center", ncol=columns, frameon=False, bbox_to_anchor=(0.5, y), fontsize=11)


def globe(ax, picture):
    """A picture of the whole planet with its circles of latitude."""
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
    ax.set_xlim(-2.2, 2.02)
    ax.set_ylim(-1.01, 1.01)
    ax.axis("off")


def planet(source, target):
    d = load(source)
    picture = np.clip(paint(d) * shade(d["height"], 1, 1, 0.00016), 0, 1)
    fig = plt.figure(figsize=(14, 8.4), dpi=110)
    globe(fig.add_axes([0.01, 0.12, 0.98, 0.78]), picture)
    title(fig, "The commonest tree at each place on the planet", "Paler colours: trees stand further apart.")
    key(fig, list(TREES), list(BARE), y=0.01)
    save(fig, target)


def edge_of(ax, on, ink):
    """A line round the places where `on` holds."""
    m = mollweide(np.repeat(on[..., None], 3, 2).astype(float))[..., 0]
    y, x = np.mgrid[-1:1:m.shape[0] * 1j, -2:2:m.shape[1] * 1j]
    m = np.ma.masked_where(x**2 / 4 + y**2 > 0.985, boxed(m, 9))
    ax.contour(x, -y, m, levels=[0.5], colors=ink, linewidths=0.8)


def climate(source, target):
    d = load(source)
    warm = LinearSegmentedColormap.from_list("warm", ["#123a6b", "#3f7fbf", "#a9c9e6", "#f1efec", "#f3b48c", "#d9622b", "#7f2410"])
    wet = LinearSegmentedColormap.from_list("wet", ["#f4ead2", "#cfe0e6", "#86b8d6", "#3a80b8", "#124a80", "#08264a"])
    fig = plt.figure(figsize=(11, 13), dpi=110)
    title(fig, "The planet's climate", "Worked out from height, latitude, mountains and the planet's own dry belts.")
    sheets = [
        ("Mean temperature of the year, °C", d["mean"], warm, [-30, -20, -10, -5, 0, 5, 10, 15, 20, 25, 30],
         d["white"] > 0.925, INK, "Black line: the edge of the snow the planet itself draws."),
        ("Rain and snow in a year, mm", d["rain"], wet, [0, 100, 250, 500, 750, 1000, 1500, 2000, 2500],
         d["sand"] > 0.5, "#8a4b12", "Brown line: the edge of the sand the planet itself draws."),
    ]
    for k, (name, field, colours, steps, on, ink, said) in enumerate(sheets):
        low = 0.5 - 0.47 * k
        ax = fig.add_axes([0.02, low + 0.06, 0.96, 0.345])
        norm = BoundaryNorm(steps, colours.N, extend="both" if k == 0 else "max")
        globe(ax, colours(norm(field))[..., :3])
        edge_of(ax, on, ink)
        fig.text(0.05, low + 0.415, name, fontsize=14)
        fig.text(0.95, low + 0.415, said, ha="right", fontsize=11, color=ink)
        bar = fig.add_axes([0.2, low + 0.04, 0.6, 0.012])
        fig.colorbar(plt.cm.ScalarMappable(norm, colours), cax=bar, orientation="horizontal", ticks=steps)
    save(fig, target)


def smoothed(d, n):
    """Forest averaged over n by n points, so that single rocks do not speckle it."""
    names = list(TREES)
    out = dict(d)
    out["cover"] = boxed(d["cover"], n)
    for name in names:
        out[name] = boxed(d[name] * d["cover"], n) / np.maximum(out["cover"], 1e-6)
    return out


def range_(source, south, north, west, east, target):
    south, north, west, east = map(float, (south, north, west, east))
    d = smoothed(load(source), 3)
    high, wide = d["height"].shape
    middle = np.cos(np.radians((south + north) / 2))
    width, height = (east - west) * 111.2 * middle, (north - south) * 111.2
    picture = np.clip(paint(d) * shade(d["height"], width / wide * 1000, height / high * 1000, 0.55), 0, 1)
    fig = plt.figure(figsize=(13, 12), dpi=110)
    ax = fig.add_axes([0.05, 0.09, 0.9, 0.83])
    ax.imshow(picture, extent=[0, width, 0, height], interpolation="nearest")
    x, y = np.linspace(0, width, wide), np.linspace(height, 0, high)
    lines = ax.contour(x, y, boxed(d["height"], 9), levels=range(1000, 7001, 1000), colors=INK, linewidths=0.5, alpha=0.6)
    ax.clabel(lines, fmt="%d m", fontsize=8)
    at = lambda la, lo: ((lo - west) * 111.2 * middle, (la - south) * 111.2)
    a, b = at(35.97, 82.05), at(35.66, 82.37)
    ax.plot([a[0], b[0]], [a[1], b[1]], color="#ffffff", lw=4)
    ax.plot([a[0], b[0]], [a[1], b[1]], color=INK, lw=1.8)
    q = at(35.7977, 82.22827)
    ax.plot(*q, "s", ms=9, mfc="none", mec="#ffffff", mew=4)
    ax.plot(*q, "s", ms=9, mfc="none", mec=INK, mew=1.8)
    note = dict(fontsize=11, bbox=dict(boxstyle="round,pad=0.25", fc="white", ec="none", alpha=0.85))
    ax.annotate("the way up", a, xytext=(8, 2), textcoords="offset points", **note)
    ax.annotate("the square kilometre", q, xytext=(14, -18), textcoords="offset points", **note)
    ax.plot([4, 24], [4, 4], color=INK, lw=3, solid_capstyle="butt")
    ax.text(14, 5, "20 km", ha="center", va="bottom", **note)
    ax.set_xlim(0, width), ax.set_ylim(0, height)
    ax.axis("off")
    title(fig, "One mountain range", "The commonest tree at each place. Paler colours: trees stand further apart. Thin lines: height.")
    used = [n for n in TREES if (d[n] * d["cover"]).max() > 0.1]
    key(fig, used, list(BARE), y=0.02, columns=5)
    save(fig, target)


def square(trees, ground, target, name="One square kilometre, tree by tree"):
    by_preset = {n.lower().replace(" ", "-"): n for n in TREES}
    rows = list(csv.DictReader(open(trees)))
    rows.sort(key=lambda t: float(t["height m"]))
    d = load(ground)
    half = 500
    fig = plt.figure(figsize=(13, 14.2), dpi=110)
    ax = fig.add_axes([0.05, 0.09, 0.9, 0.84])
    side = np.linspace(-half, half, d["height"].shape[0])
    lit = shade(d["height"], 4, 4, 0.25)
    ax.imshow(np.clip(rgb("#e4dccb") * lit, 0, 1), extent=[-half, half, -half, half], interpolation="bilinear")
    colours = [TREES[by_preset[t["preset"]]] for t in rows]
    crowns = [Circle((float(t["east m"]), float(t["north m"])), max(float(t["crown radius m"]), 0.6)) for t in rows]
    ax.add_collection(PatchCollection(crowns, facecolors=colours, edgecolors="#00000066", linewidths=0.25))
    lines = ax.contour(side, -side, boxed(d["height"], 5), levels=range(0, 5000, 50), colors=INK, linewidths=0.8, alpha=0.8)
    ax.clabel(lines, fmt="%d m", fontsize=9)
    ax.plot([-480, -380], [-480, -480], color=INK, lw=3, solid_capstyle="butt")
    ax.text(-430, -474, "100 m", ha="center", va="bottom", fontsize=11, bbox=dict(boxstyle="round,pad=0.25", fc="white", ec="none", alpha=0.85))
    ax.set_xlim(-half, half), ax.set_ylim(-half, half)
    ax.axis("off")
    count = {n: sum(by_preset[t["preset"]] == n for t in rows) for n in TREES}
    title(fig, name, f"{len(rows):,} trees, each circle one crown at its true width. North is up.")
    marks = [Patch(facecolor=TREES[n], edgecolor="#888888", linewidth=0.5, label=f"{n}: {c:,}") for n, c in count.items() if c]
    marks += [Patch(facecolor="#e4dccb", edgecolor="#888888", linewidth=0.5, label="Open ground")]
    marks += [Line2D([], [], color=INK, lw=0.8, label="Height, every 50 m")]
    fig.legend(handles=marks, loc="lower center", ncol=4, frameon=False, bbox_to_anchor=(0.5, 0.03), fontsize=12)
    save(fig, target)


def line(source, kilometres, target):
    """Averaged over every 250 m of the way: rocks a few metres apart would draw as spikes."""
    d = {k: v[0] for k, v in load(source).items()}
    bins = round(float(kilometres) * 4)
    where = np.minimum((np.arange(d["height"].size) * bins) // d["height"].size, bins - 1)
    mean = lambda f: np.bincount(where, f) / np.bincount(where)
    full_x = np.linspace(0, float(kilometres), d["height"].size)
    h, x = d["height"], full_x
    mid = (np.arange(bins) + 0.5) / bins * float(kilometres)
    crowns = {n: np.interp(x, mid, mean(d["cover"] * d[n])) for n in TREES}
    cover = sum(crowns.values())
    fig = plt.figure(figsize=(14, 7.8), dpi=110)
    ax = fig.add_axes([0.065, 0.2, 0.91, 0.69])
    low = min(h.min() - 150, 0)
    ax.fill_between(x, low, h, color="#e4e2de", lw=0)
    names = [n for n in TREES if crowns[n].max() > 0.02]
    top, full = h.copy(), 0.16 * (h.max() - low)
    for n in names:
        ax.fill_between(x, top, top + crowns[n] * full, color=TREES[n], lw=0)
        top = top + crowns[n] * full
    reasons = bare({k: v[None] for k, v in d.items()})[0]
    none = cover < 0.03
    for r, (hex_, _) in BARE.items():
        ax.fill_between(x, h, h + 0.014 * (h.max() - low), where=none & (reasons == r), color=hex_, edgecolor="#999999", lw=0.4)
    ax.plot(x, h, color=INK, lw=1)
    ax.set_xlim(x[0], x[-1])
    ax.set_ylim(low, h.max() + 1.1 * full)
    ax.set_xlabel("Distance along the way, km")
    ax.set_ylabel("Height, m")
    for side in ("top", "right"):
        ax.spines[side].set_visible(False)
    last = np.flatnonzero(cover > 0.03).max()
    snow = np.flatnonzero(reasons == "snow").min()
    for k, said in ((last, f"last trees, {h[last]:,.0f} m"), (snow, f"snow all year from {h[snow]:,.0f} m")):
        ax.annotate(said, (x[k], h[k] + 60), xytext=(-150, 62), textcoords="offset points", fontsize=12,
                    arrowprops=dict(arrowstyle="-", color=QUIET, lw=0.8))
    title(fig, "The trees on the way up one mountain",
          "The coloured band is the forest: the thicker it is, the more of the ground lies under crowns. Each colour takes its share.", x=0.065)
    key(fig, names, [r for r in BARE if (none & (reasons == r)).mean() > 0.01], y=0.015)
    save(fig, target)


if __name__ == "__main__":
    drawn = {"planet": planet, "climate": climate, "range": range_, "square": square, "line": line}
    drawn[sys.argv[1]](*sys.argv[2:])
