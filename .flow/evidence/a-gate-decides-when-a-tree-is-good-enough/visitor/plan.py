"""The drawing plan and the judges' items of the visitors' final trees, under neutral names.

  python3 -I visitor/plan.py <raw/v> <visitors.json> <plan out> <items out> <key out>
The key, outside the worktree, ties a neutral name to a visit.
"""
import json, os, random, sys
from visits import WANTED

visits, key, plan_out, items_out, key_out = sys.argv[1:6]
key = json.load(open(key))
names = random.Random("trees").sample([a + b + c for a in "bdfgklmnprstvw" for b in "aeiou" for c in "bdgklmnprst"], len(key))
AGE = {"rowan": 30, "poplar": 50, "tidewatcher": 60}
plan, items, tied = [], [], {}
for (visit, k), name in zip(random.Random("order").sample(sorted(key.items()), len(key)), names):
    f = json.load(open(f"{visits}/{visit}/server/tree.json"))["family"]
    seed = f["skeleton"]["seed"]
    plan.append({"item": name, "families": [f], "seeds": [seed, seed + 100, seed + 200]})
    brief = WANTED[k["request"]].replace(" I want to publish it in the library later.", "")
    title = {"rowan": "Rowan (Sorbus aucuparia)", "poplar": "Black poplar (Populus nigra)", "tidewatcher": "The Tidewatcher"}[k["request"]]
    # One species a batch is the rule elsewhere; here three requests make six batches of three.
    items.append({"item": name, "species": f"{k['request']}", "name": title, "brief": brief, "claimed_age": AGE[k["request"]], "claimed_phase": f["bloom"]["displayPhase"], "set": "visitor", "pack": None})
    tied[name] = k | {"visit": visit, "age_made": f["age"], "seed": seed}
json.dump(plan, open(plan_out, "w")); json.dump(items, open(items_out, "w"), indent=1); json.dump(tied, open(key_out, "w"), indent=1)
