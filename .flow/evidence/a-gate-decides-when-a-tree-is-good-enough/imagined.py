"""Scores part 2 A: one brief for imagined and real trees.

  python3 -I imagined.py <key3.json> <key.json> raw/imagined raw/run
Bar (PROTOCOL-2.md, change 1): at most 1 of 11 unfaithful trees passed, at least 8 of 10
faithful ones passed, at most 2 of 10 verdicts on real trees changed against the same judge's
answer to the real-tree brief.
"""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import score

mind, main_key = {k["item"]: k for k in json.load(open(sys.argv[1]))}, {k["item"]: k for k in json.load(open(sys.argv[2]))}
run, before = sys.argv[3:5]
said = {j: score.read(run, "unified", j) for j in ("astra", "opus", "neon")}
was = {j: score.read(before, "informed", j) for j in said}
true = [i for i, k in mind.items() if k["kind"] == "sound"]
false = [i for i, k in mind.items() if k["kind"] != "sound" and k["strength"] != "subtle"]
subtle = [i for i, k in mind.items() if k["strength"] == "subtle"]
real = [i for i in said["astra"] if i not in mind]
# A card fault is the picture's, not the tree's: it neither passes nor refuses the tree.
for j, got in said.items():
    v = {i: a["coded"] for i, a in got.items()}
    changed = [i for i in real if v[i] != was[j][i]["coded"]]
    print(f"{j:6} unfaithful passed {score.share(sum(v[i] == 'PASS' for i in false), len(false))}  faithful passed {score.share(sum(v[i] == 'PASS' for i in true), len(true))}"
          f"  (refused {sum(v[i] == 'REFUSE' for i in true)}, card {sum(v[i] == 'CARD' for i in true)}, asked {sum(v[i] == 'DOUBT' for i in true)})"
          f"  subtle passed {sum(v[i] == 'PASS' for i in subtle)}/{len(subtle)}  real changed {len(changed)}/{len(real)}  unread {sum(bool(a.get('unread')) for a in got.values())}")
for i in [*true, *false, *subtle, *real]:
    k = mind.get(i) or main_key[i]
    print(f"\n{i} {k['kind']} {k['strength'] or '-'} | {k.get('name', k['species'])} | {k['truth'][:80]}")
    for j in said:
        print(f"   {j:6}{said[j][i]['coded']:7}{'(was ' + was[j][i]['coded'] + ') ' if i in was[j] else ''}{said[j][i]['text'][:330]}")
