"""The two arms score.py does not cover: the owner's recorded verdicts, and Jev on the pictures.

  python3 -I score_rest.py <key.json> <owner.json> <run dir>
"""
import json, os, re, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from score import coded, findings

key_path, owner_path, run = sys.argv[1:4]
owner = json.load(open(owner_path))
for judge in ("neon", "astra", "opus"):
    path = f"{run}/answers/owner.{judge}.0.txt"
    if not os.path.exists(path):
        continue
    said = {}
    for line in open(path):
        c = [x.strip().strip("`*") for x in line.strip().strip("|").split("|")]
        if len(c) > 3 and c[0].replace(".jpg", "") in owner:
            f = findings("|".join(c[3:]))
            said[c[0].replace(".jpg", "")] = (coded(f, re.search("PASS|REFUSE|DOUBT", c[2])[0]), c[1], "|".join(c[3:]))
    held = lambda v: [(k, said.get(k, ("-", "", ""))) for k, o in owner.items() if o["owner"] == v]
    print(f"{judge}: agrees with {sum(s[0] == 'REFUSE' for _, s in held('REFUSE'))}/8 of the owner's refusals, {sum(s[0] == 'PASS' for _, s in held('PASS'))}/4 of his acceptances; "
          f"marks {sum(o['marks'][0] in said.get(k, ('', '', ''))[1] for k, o in owner.items())}/12")
    if "-v" in sys.argv:
        for k, o in owner.items():
            print("  ", o["owner"], "|", o["what"], "|", o["words"], "|", *said.get(k, ("-",))[::2])

key = {k["item"]: k for k in json.load(open(key_path))}
jev = json.load(open(run + "/jev.json")) if os.path.exists(run + "/jev.json") else {}
if jev:
    good = {i: a["answers"]["good"]["noul"] for i, a in jev.items()}
    sound = [v for i, v in good.items() if key[i]["kind"] == "sound"]
    for strengths in (("gross",), ("medium",), ("gross", "medium"), ("subtle",)):
        bad = [v for i, v in good.items() if key[i]["strength"] in strengths]
        won = sum((s > b) + .5 * (s == b) for s in sound for b in bad)
        print(f"Jev ranks a sound tree above a {' or '.join(strengths)} one in {won / len(sound) / len(bad):.0%} of the pairs")
    for cut in sorted({.5, *sound}):
        bad = [i for i, v in good.items() if v >= cut and key[i]["strength"] in ("gross", "medium")]
        print(f"  cut {cut:.2f}: sound passed {sum(s >= cut for s in sound)}/{len(sound)}, false passes {len(bad)}/32")
