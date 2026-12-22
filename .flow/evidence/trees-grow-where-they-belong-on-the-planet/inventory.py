"""What national forest inventories found near each European place: of the plots
within RADIUS km, the share that hold each species (EU-Forest, Mauri et al. 2017, CC0).

    uv run --with pandas --with pyproj --no-project python -I inventory.py EU-Forest-species.csv PLACES.csv COORDINATES.csv
"""
import sys

import pandas as pd
from pyproj import Transformer

RADIUS = 25
OURS = ["Fagus sylvatica", "Picea abies", "Pinus sylvestris", "Betula pendula"]

plots = pd.read_csv(sys.argv[1], usecols=["X", "Y", "SPECIES NAME"]).drop_duplicates()
to_grid = Transformer.from_crs(4326, 3035, always_xy=True)
for line in open(sys.argv[2]):
    name, lat, lon = line.strip().split(",")
    x, y = to_grid.transform(float(lon), float(lat))
    near = plots[(plots.X - x) ** 2 + (plots.Y - y) ** 2 < (RADIUS * 1000) ** 2]
    count = len(near[["X", "Y"]].drop_duplicates())
    if count < 5:
        print(f"{name}: {count} plots, too few to say")
        continue
    share = near["SPECIES NAME"].value_counts() / count
    ours = ", ".join(f"{s} {100 * share.get(s, 0):.0f}%" for s in OURS)
    rest = ", ".join(f"{s} {100 * v:.0f}%" for s, v in share.items() if s not in OURS)
    print(f"{name}: {count} plots | {ours} | others: {', '.join(rest.split(', ')[:4])}")
