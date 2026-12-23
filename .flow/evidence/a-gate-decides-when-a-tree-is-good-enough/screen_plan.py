"""The drawing plan for another machine: the species that wait to be published, five benchmark
trees that are drawn on both machines, and the imagined trees of part 2.

  python3 -I screen_plan.py <publish-set.json> <families dir> <benchmark plan.json> <imagined plan.json> <out.json.gz>

One item a species: the family as the library would store it, at its own seed and two others.
"""
import gzip, json, sys

chosen, families, bench, imagined, out = sys.argv[1:6]
SAME = ("res", "pid", "mab", "fuz", "pom")
plan = []
for e in json.load(open(chosen)):
    if e["state"] in ("publish", "ask"):  # the four held for the browser crash stay out
        family = json.load(open(f"{families}/s_{e['index']:03d}.json"))
        plan.append({"item": f"s{e['index']:03d}", "species": e["index"], "common": e["common_name"], "scientific": e["scientific_name"],
                     "families": [family], "seeds": [e["seed"], e["seed"] + 100, e["seed"] + 200]})
for e in json.load(open(bench)):
    if e["item"] in SAME:
        plan.append({"item": "same-" + e["item"], "families": e["families"], "seeds": e["seeds"]})
for e in json.load(open(imagined)):
    plan.append({"item": e["item"], "families": e["families"], "seeds": e["seeds"]})
with gzip.GzipFile(out, "wb", mtime=0) as f:
    f.write(json.dumps(plan, separators=(",", ":")).encode())
print(len(plan), "items")
