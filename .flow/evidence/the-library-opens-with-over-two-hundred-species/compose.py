"""Writes each species' final rows: hydrated, its season, then changes.json.
  python3 -I compose.py <fam2 dir> <changes.json> <out dir>"""
import glob, json, os, sys

source, changes, out = sys.argv[1:4]
changed = json.load(open(changes))
os.makedirs(out, exist_ok=True)
for path in sorted(glob.glob(source + "/s_*.json")):
    name = os.path.basename(path)
    family = json.load(open(path))
    for row, value in changed.get(str(int(name[2:5])), {}).items():
        *groups, key = row.strip("/").split("/")
        at = family
        for g in groups:
            at = at[g]
        assert key in at, (name, row)
        at[key] = value
    json.dump(family, open(f"{out}/{name}", "w"))
