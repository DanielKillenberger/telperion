"""Where a real place's soil ranks among Germany's forest soils, from the
published world map SoilGrids 2.0 (Poggio et al. 2021, 5 km, CC-BY 4.0).

    uv run --with numpy --with pandas --with pyproj --with rasterio --no-project python -I \\
        soil.py SOILGRIDS_FOLDER EU-Forest-species.csv ASKED.csv COORDINATES.csv WITHOUT.csv WITH.csv

Three things count alike, after the Polish forest service's site soil index
(SIG; Brozek 2010): fine grains, which sand lacks, sourness, and nitrogen squared
over carbon in the top. The index has a fourth, lime and other bases, which the
map does not show. Each is ranked among the soils under Germany's forest plots,
the three ranks are averaged, and the average is ranked again.

ASKED holds lines as `belong ask` reads them. Each comes out once for every
forest plot of EU-Forest within RADIUS km, with the soil there; where fewer than
five are known, once for every cell of the map in that circle. WITHOUT holds the
same lines without soil. Average the answers by name (`compare.py`).
"""
import sys

import numpy as np
import pandas as pd
import rasterio
from pyproj import Transformer

RADIUS = 25_000
CELL = 5_000
folder, plots, asked, where, without, with_ = sys.argv[1:]


def layer(name):
    with rasterio.open(f"{folder}/{name}.tif") as f:
        values = f.read(1).astype(float)
        values[(values == f.nodata) | (values <= 0)] = np.nan
        return values, ~f.transform, f.crs


sand, to_cell, crs = layer("sand_15-30cm")
sour = layer("phh2o_15-30cm")[0]
nitrogen = layer("nitrogen_0-5cm")[0]
carbon = layer("soc_0-5cm")[0]
PARTS = [-sand, sour, nitrogen**2 / carbon]


def at(x, y):
    """The three parts at places on the map's own grid, one row each."""
    column = np.floor(x * to_cell.a + to_cell.c).astype(int)
    line = np.floor(y * to_cell.e + to_cell.f).astype(int)
    found = np.column_stack([part[line, column] for part in PARTS])
    return found[~np.isnan(found).any(axis=1)]


def rank(values, among):
    return np.searchsorted(np.sort(among), values) / len(among)


forest = pd.read_csv(plots, usecols=["X", "Y", "COUNTRY"]).drop_duplicates()
on_map = Transformer.from_crs(3035, crs, always_xy=True)
german = forest[forest.COUNTRY == "Germany"]
german = at(*on_map.transform(german.X.values, german.Y.values))


def middle(rows):
    return np.mean([rank(rows[:, k], german[:, k]) for k in range(3)], axis=0)


known = middle(german)
to_grid = Transformer.from_crs(4326, 3035, always_xy=True)
to_map = Transformer.from_crs(4326, crs, always_xy=True)
places = {line.split(",")[0]: line.strip() for line in open(asked) if line.strip()}
bare, full = [], []
for line in open(where):
    name, lat, lon = line.strip().split(",")
    x, y = to_grid.transform(float(lon), float(lat))
    near = forest[(forest.X - x) ** 2 + (forest.Y - y) ** 2 < RADIUS**2]
    near = near[["X", "Y"]].drop_duplicates()
    if len(near) >= 5:
        soils = at(*on_map.transform(near.X.values, near.Y.values))
    else:
        x, y = to_map.transform(float(lon), float(lat))
        steps = np.arange(-RADIUS, RADIUS + 1, CELL)
        dx, dy = (v.ravel() for v in np.meshgrid(steps, steps))
        inside = dx**2 + dy**2 <= RADIUS**2
        soils = at(x + dx[inside], y + dy[inside])
    bare.append(places[name])
    if len(soils) == 0:
        print(f"{name}: no soil on the map")
        full.append(places[name])
        continue
    ranks = rank(middle(soils), known)
    full += [f"{places[name]},{r:.3f}" for r in ranks]
    kind = "plots" if len(near) >= 5 else "cells"
    low, mid, high = np.quantile(ranks, [0.1, 0.5, 0.9])
    print(f"{name}: {len(soils)} {kind}, richer than {low:.2f} / {mid:.2f} / {high:.2f} of Germany's forests (a tenth, middle, nine tenths)")
open(without, "w").write("\n".join(bare) + "\n")
open(with_, "w").write("\n".join(full) + "\n")
