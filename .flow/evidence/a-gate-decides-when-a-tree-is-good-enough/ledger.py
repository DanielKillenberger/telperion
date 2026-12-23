"""Keeps the count of the screening. raw/ledger.json holds every judgement of every species, LEDGER.md shows the latest.

  python3 -I ledger.py <publish-set.json> [<batch name> <list.json> ...]

A judgement added later for a species already judged counts as "repaired and judged again".
raw/sealed.txt lists the species whose outcome is not shown until the owner has answered his page.
"""
import collections, datetime, json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
held, seal = HERE + "/raw/ledger.json", HERE + "/raw/sealed.txt"
names = {str(e["index"]): e for e in json.load(open(sys.argv[1]))}
ledger = json.load(open(held)) if os.path.exists(held) else {}
for name, path in zip(sys.argv[2::2], sys.argv[3::2]):
    for r in json.load(open(path)):
        past = ledger.setdefault(str(r["species"]), [])
        past[:] = [p for p in past if p["batch"] != name] + [{"batch": name, "date": str(datetime.date.today()), "outcome": r["outcome"], "reasons": r["reasons"]}]
json.dump(ledger, open(held, "w"), indent=1)
sealed = set(open(seal).read().split()) if os.path.exists(seal) else set()
now = {s: ledger[s][-1] if s in ledger else {"outcome": "not judged", "reasons": [], "batch": ""} for s in names}
again = {s for s in ledger if len(ledger[s]) > 1}
for s in sealed & now.keys():
    now[s] = now[s] | {"outcome": "sealed"}
count = collections.Counter(v["outcome"] for v in now.values())
second = collections.Counter(now[s]["outcome"] for s in again)
WORDS = ("publish", "fix", "fix the card", "ask the owner", "not judged") + (("sealed",) if sealed else ())
out = ["# Ledger of the screening", "", f"{len(names)} species wait. Latest outcome of each, {datetime.date.today():%-d %b %Y}. Nothing is published by it.", "",
       "| outcome | species | of these repaired and judged again |", "|---|---:|---:|"]
out += [f"| {w} | {count[w]} | {second[w]} |" for w in WORDS] + [f"| all | {len(names)} | {len(again)} |", ""]
if sealed:
    out += [f"{len(sealed)} of them stand on the owner's page. Their outcome is not shown until he has answered.", ""]
out += ["| # | species | outcome | batch | main reasons |", "|---:|---|---|---|---|"]
for s in sorted(names, key=int):
    v = now[s]
    shown = ("sealed", "", "") if s in sealed else (v["outcome"], v["batch"] + (" (again)" if s in again else ""), "; ".join(v["reasons"][:3]).replace("|", "/"))
    out.append(f"| {s} | {names[s]['common_name']} | " + " | ".join(shown) + " |")
open(HERE + "/LEDGER.md", "w").write("\n".join(out) + "\n")
print(dict(count), "again:", len(again))
