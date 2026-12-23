"""Writes publish-set.json: every species with its texts, sources, final rows and state.
  python3 -I prepare.py <exported library sqlite> <final families dir>"""
import json, os, sqlite3, sys

AUTHOR = "Daniel Killenberger"
HELD = "The Studio loses the graphics device on a sharp screen (STUDIO.md)."
STATES = {70: ("held", HELD), 150: ("held", HELD), 151: ("held", HELD), 152: ("held", HELD),
          30: ("ask", "Narrow at the foot."), 114: ("ask", "No catkins to be seen."),
          178: ("ask", "Its portrait shows the flat fan of leaves from the side, as a stick.")}
# The library shows the newest first, so these well-known, quick trees are sent last.
FRONT = [int(i) for i in open("front.txt").read().split()] if os.path.exists("front.txt") else []

base, families = sys.argv[1:3]
db = sqlite3.connect(f"file:{base}?mode=ro", uri=True)
stored = {row[0]: row[1:] for row in db.execute(
    "SELECT common_name, scientific_name, tags_json, licence, summary, provenance_json FROM trees")}
manifest = {e["index"]: e for e in json.load(open(os.path.expanduser("~/Projects/telperion-species/all200_manifest.json")))}
texts = json.load(open("texts.json"))
for index, e in json.load(open("added.json")).items():
    manifest[int(index)] = e
    stored[e["common_name"]] = (e["scientific_name"], json.dumps(e["tags"]), e["licence"], e["summary"], json.dumps(e["provenance"]))
out = []
for line in open("verdicts.txt"):
    index, verdict = line.split(" ")[:2]
    if verdict == "out":
        continue
    index = int(index)
    name = manifest[index]["common_name"]
    scientific, tags, licence, summary, provenance = stored[name]
    fixed = texts.get(str(index), {})
    family = json.load(open(f"{families}/s_{index:03d}.json"))
    state, why = STATES.get(index, ("publish", ""))
    out.append({"index": index, "state": state, "why": why,
        "common_name": fixed.get("common_name", name), "scientific_name": fixed.get("scientific_name", scientific),
        "tags": json.loads(tags), "author": AUTHOR, "licence": licence, "summary": fixed.get("summary", summary),
        "family": family, "seed": family["skeleton"]["seed"], "age": family["age"], "provenance": json.loads(provenance)})
out.sort(key=lambda e: (e["index"] in FRONT, -FRONT.index(e["index"]) if e["index"] in FRONT else -e["index"]))
with open("publish-set.json", "w") as f:
    f.write("[\n" + ",\n".join(json.dumps(e, ensure_ascii=False, separators=(",", ":")) for e in out) + "\n]\n")
print(len(out), {s: sum(e["state"] == s for e in out) for s in ("publish", "held", "ask")})
