"""gen.py <template.json> <out-dir> <name> <spread> ...: one overlay a spread.

Each is the template with /canopy/leafletFanSpread set, written as
<out-dir>/<name>-<three digits>.json.
"""
import json
import os
import sys

template, out, name = sys.argv[1:4]
table = json.load(open(template))
for spread in sys.argv[4:]:
    value = float(spread)
    table["canopy"]["leafletFanSpread"] = value
    path = os.path.join(out, f"{name}-{round(value * 100):03d}.json")
    with open(path, "w") as f:
        json.dump(table, f, indent=1)
    print(path)
