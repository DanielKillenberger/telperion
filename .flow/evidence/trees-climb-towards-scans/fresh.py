"""Set trees nobody has read aside, before the next climb.

  fresh.py <species.json> <botanical name> <metres clear> <a band> [seed]

Drawn by chance within each size band from the city's trees that are in no half
yet and stand so clear of the next scanned tree; written into the split as
`fresh`. `climb.py` then fits both old halves and judges by this one."""

import csv
import json
import random
import sys

path, name, clear, each, *seed = sys.argv[1:]
species = json.load(open(path))
split = json.load(open(species["split"]))
read = {i for n, ids in split.items() if n != "fresh" for i in ids} | set(species.get("out", {}))
rng, fresh, trunk = random.Random(int(seed[0]) if seed else 2), [], {}
trees = [t for t in csv.reader(open("/var/tmp/climb/all.csv")) if t[1] == name and t[0] not in read]
for band in species["bands"]:
    low, high = band["trunk"]
    here = sorted(t[0] for t in trees if low <= float(t[2]) < high and float(t[6]) >= float(clear))
    fresh += rng.sample(here, min(int(each), len(here)))
    print(band["name"], len(here), "unread and clear,", min(int(each), len(here)), "set aside")
split["fresh"] = sorted(fresh)
json.dump(split, open(species["split"], "w"), indent=1)
species["trunk"] |= {t[0]: float(t[2]) for t in trees if t[0] in fresh}
json.dump(species, open(path, "w"), indent=1)
