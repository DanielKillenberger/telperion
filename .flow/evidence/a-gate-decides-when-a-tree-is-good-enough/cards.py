"""Draws the library cards of a plan on the desk with cards.mjs, fifteen trees a hold of the graphics card.

  python3 -I cards.py <plan.json[.gz]> <drawn dir>     from the repository root, after npm run build

NODE names a node that knows --experimental-transform-types (24; 26 has dropped it).
Cards that exist are kept. The species that stop the browser go last and alone.
"""
import gzip, json, os, subprocess as sp, sys
HERE = os.path.dirname(os.path.abspath(__file__))
STOPS = (70, 135, 150, 151, 152)
plan, out = sys.argv[1:3]
items = [e for e in json.load(gzip.open(plan) if plan.endswith(".gz") else open(plan)) if not os.path.exists(f"{out}/{e['item']}/card.jpg")]
light = [e for e in items if e.get("species") not in STOPS]
parts = [light[k:k + 15] for k in range(0, len(light), 15)] + [[e] for e in items if e not in light]
for n, part in enumerate(parts):
    for e in part:
        os.makedirs(f"{out}/{e['item']}", exist_ok=True)
    path = f"{out}/cards-now.json"
    with open(path, "w") as f:
        json.dump(part, f)
    r = sp.run(["telperion-heavy", "4", "--threads", "3", "--", "flock", "-o", "/tmp/telperion-gpu.lock", "timeout", "540",
                os.environ.get("NODE", "node"), "--experimental-transform-types", HERE + "/cards.mjs", path, out], capture_output=True, text=True)
    missing = [e["item"] for e in part if not os.path.exists(f"{out}/{e['item']}/card.jpg")]
    print(n + 1, "of", len(parts), "no card:", ", ".join(missing) or "none", r.stdout[-300:] + r.stderr[-300:] if missing else "", flush=True)
