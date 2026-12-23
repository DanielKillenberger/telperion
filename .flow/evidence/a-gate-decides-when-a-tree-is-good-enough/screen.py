"""Screens trees by the recommended process (RESULT.md). No model is called here: a session starts the
judges by briefs/runner.md and `collect.py` stores what they answer.

  python3 -I screen.py facts  <plan.json.gz>                      species without a facts pack, for briefs/facts.md
  python3 -I screen.py first  <plan.json.gz> <drawn> <run>        bundles for Astra, <run>/lines-1.txt
  python3 -I screen.py second <plan.json.gz> <drawn> <run>        what Astra or the numbers refuse, bundled for Opus, <run>/lines-2.txt
  python3 -I screen.py list   <plan.json.gz> <drawn> <run>        <run>/LIST.md and <run>/list.json

Options of the last three: --species 1,2,3 judges only these; --controls <controls.json> mixes in five trees whose
answer is known, three faulty and two shipped presets, a different five for each run (R11). They carry neutral
names like all others. The list says what became of them and leaves them out of the counts.

--no-card judges the trees without their library card, while the card painter is being mended.

Outcomes: publish; fix (both refuse, with what is wrong); ask the owner (one doubts, or the two differ);
fix the card (only the card misleads); not judged (no picture, or a judge did not open them).
"""
import gzip, json, os, subprocess as sp, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import rules, score

STOPS = (70, 135, 150, 151, 152)  # these stop the browser today; they are judged from the stills and marked
opt = lambda k: sys.argv[sys.argv.index(k) + 1] if k in sys.argv else ""
step, plan = sys.argv[1], [e for e in json.load(gzip.open(sys.argv[2])) if "species" in e]
if opt("--species"):
    plan = [e for e in plan if str(e["species"]) in opt("--species").split(",")]
pack = lambda e: f"{HERE}/raw/packs/{e['species']:03d}/checked.json"
held = f"{HERE}/facts.json.gz"
for name, facts in (json.load(gzip.open(held)) if os.path.exists(held) else {}).items():
    if not os.path.exists(f"{HERE}/raw/packs/{name}/checked.json"):
        os.makedirs(f"{HERE}/raw/packs/{name}", exist_ok=True)
        json.dump(facts, open(f"{HERE}/raw/packs/{name}/checked.json", "w"))
if step == "facts":
    print("\n".join(f"{e['species']:03d} {e['scientific']} ({e['common']})" for e in plan if not os.path.exists(pack(e))))
    sys.exit()

drawn, run = sys.argv[3:5]
ARM = "nocard" if "--no-card" in sys.argv else "nophotos"
there = lambda e: os.path.exists(pack(e)) and all(os.path.exists(f"{drawn}/{e['item']}/{f}") for f in ("whole.jpg", "close.jpg", "numbers.json") + (() if "--no-card" in sys.argv else ("card.jpg",)))
ready = [e for e in plan if there(e)]
controls = []
if opt("--controls"):
    known, turn = json.load(open(opt("--controls"))), sum(map(ord, os.path.basename(run.rstrip("/"))))
    mine = {e["species"] for e in plan}
    for want, many in ((lambda k: k["strength"] and k["before"] == "REFUSE", 3), (lambda k: not k["strength"] and k["before"] == "PASS", 2)):
        fit = [k for k in known if want(k) and k["species"] not in mine]
        for n in range(many):
            fit = [k for k in fit if k["species"] not in {c["species"] for c in controls}]
            controls.append(fit[(turn * 7 + n * 11) % len(fit)])
    for k in controls:
        if not os.path.exists(f"{drawn}/{k['item']}"):
            os.symlink(f"{k['drawn']}/{k['item']}", f"{drawn}/{k['item']}")
ready += [{"item": k["item"], "species": k["species"], "families": [{"age": k["claimed_age"], "bloom": {"displayPhase": k["claimed_phase"]}}]} for k in controls]
date = lambda e: (e["families"][0]["age"], e["families"][0]["bloom"]["displayPhase"])
counted = {e["item"]: rules.judge(json.load(open(pack(e))), json.load(open(f"{drawn}/{e['item']}/numbers.json")), *date(e)) for e in ready}


def bundle(arm, judge, wanted, lines):
    os.makedirs(run + "/answers", exist_ok=True)
    items = [{"item": e["item"], "species": e["species"], "claimed_age": date(e)[0], "claimed_phase": date(e)[1]} for e in ready if e["item"] in wanted]
    json.dump(items, open(f"{run}/{arm}.items.json", "w"))
    sp.run([sys.executable, "-I", f"{HERE}/bundle.py", f"{run}/{arm}.items.json", drawn, arm, f"{run}/{arm}", "--batch", "10"], check=True)
    batches = sorted({h["batch"] for h in json.load(open(f"{run}/{arm}.json")).values()})
    open(f"{run}/{lines}", "w").writelines(f"{arm}.{judge}.{b} | {os.path.relpath(f'{run}/{arm}/{b}.md', HERE + '/../../..')}\n" for b in batches)
    print(len(items), "items,", len(batches), "sessions:", f"{run}/{lines}")


if step == "first":
    print("left out, no picture or no facts:", ", ".join(e["item"] for e in plan if e not in ready) or "none")
    bundle(ARM, "astra", set(counted), "lines-1.txt")
    sys.exit()

first = score.read(run, ARM, "astra")
refused = {i for i in counted if rules.verdict(counted[i]) == "REFUSE" or first[i]["coded"] == "REFUSE"}
if step == "second":
    bundle(ARM + "-again", "opus", refused, "lines-2.txt")
    sys.exit()

second = score.read(run, ARM + "-again", "opus")
WORD = {"PASS": "publish", "DOUBT": "ask the owner", "CARD": "fix the card", "REFUSE": "fix"}
for k in controls:
    i = k["item"]
    out = first[i]["coded"] if i not in refused else "REFUSE" if second[i]["coded"] in ("REFUSE", "CARD") else "DOUBT"
    print("control:", k["strength"] or "preset", k["truth"], "->", out, "" if k["strength"] and out != "PASS" or not k["strength"] and out == "PASS" else "  <-- NOT AS KNOWN")
rows = []
for e in plan:
    i = e["item"]
    if e not in ready or first[i].get("unread") or i in refused and second[i].get("unread"):
        rows.append(e | {"outcome": "not judged", "reasons": ["no picture, no facts, or a judge who did not open the pictures"]})
        continue
    out = first[i]["coded"] if i not in refused else "REFUSE" if second[i]["coded"] in ("REFUSE", "CARD") else "DOUBT"
    said = [("Astra", first[i]["findings"])] + ([("Opus", second[i]["findings"])] if i in refused else []) + [("measured", counted[i])]
    weight = ("fatal", "major", "unsure") if out != "PASS" else ("minor",)
    reasons = [f"{who}: {text}" for w in weight for who, found in said for _, severity, text in found if severity == w]
    if i in refused and out == "DOUBT":
        reasons.insert(0, "the second judge finds nothing serious")
    if e["species"] in STOPS:
        reasons.insert(0, "stops the browser today, judged from the stills")
    rows.append(e | {"outcome": WORD[out], "reasons": reasons, "pictures": [f"{drawn}/{i}/{p}.jpg" for p in ("whole", "close", "card") if p != "card" or ARM == "nophotos"]})
for r in rows:
    r.pop("families"), r.pop("seeds")
json.dump(rows, open(run + "/list.json", "w"), indent=1)
with open(run + "/LIST.md", "w") as f:
    for word in ("publish", "fix the card", "fix", "ask the owner", "not judged"):
        got = [r for r in rows if r["outcome"] == word]
        f.write(f"\n## {word}: {len(got)}\n\n" + "".join(f"- {r['species']} {r['common']} (*{r['scientific']}*): {'; '.join(r['reasons']) or 'no fault found'}"
                f"{' · ' + ' '.join(f'[{os.path.basename(p)[:-4]}]({os.path.relpath(p, run)})' for p in r.get('pictures', []))}\n" for r in got))
print({w: sum(r["outcome"] == w for r in rows) for w in {r["outcome"] for r in rows}}, run + "/LIST.md")
