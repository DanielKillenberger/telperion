"""The quality check of trees, step by step over one run folder. No model is
called here: the caller starts the judges and stores their answers (README.md).

  python3 -I check.py facts  <run>   the trees that still lack a facts pack
  python3 -I check.py first  <run>   the pictures and prompts for the first judge
  python3 -I check.py second <run>   what the first judge or the numbers refuse, for the second
  python3 -I check.py result <run>   <run>/RESULT.md and result.json
"""

import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import bundle
import rules
import verdict

WORD = {"PASS": "publish", "DOUBT": "ask the owner", "CARD": "fix the card", "REFUSE": "fix"}
PICTURES = ("whole.jpg", "close.jpg", "card.jpg", "numbers.json", "pairs.json")


def load(path):
    with open(path) as f:
        return json.load(f)


def lacking(run, tree):
    """The files a tree still needs before anybody can judge it."""
    needed = [f"packs/{tree['item']}/checked.json"]
    needed += [f"drawn/{tree['item']}/{name}" for name in PICTURES]
    gone = [path for path in needed if not os.path.exists(f"{run}/{path}")]
    if needed[0] not in gone and load(f"{run}/{needed[0]}")["scientific"] != tree["scientific"]:
        gone.append(f"a pack of {tree['scientific']}, not of another species")
    return gone


def measured(run, tree):
    """What the numbers say, with no judge asked."""
    pack = load(f"{run}/packs/{tree['item']}/checked.json")
    numbers = load(f"{run}/drawn/{tree['item']}/numbers.json")
    return rules.judge(pack, numbers, *bundle.date(tree))


def refused(counted, first):
    """The trees the second judge has to see, of those the first has seen."""
    return {
        i
        for i, found in counted.items()
        if i in first
        and "REFUSE" in (rules.verdict(found), verdict.coded(first[i]["findings"], first[i]["verdict"]))
    }


def settle(tree, counted, first, second):
    """One tree's row of the result: its outcome, every finding, and the severe
    ones, which sorting.md then takes by cause."""
    item = tree["item"]
    row = {k: tree[k] for k in ("item", "scientific", "common")}
    judges = {"first judge": first.get(item)}
    if second is not None:
        judges["second judge"] = second.get(item)
    if item not in counted or any(j is None or j.get("unread") for j in judges.values()):
        return row | {"outcome": "not judged", "findings": [], "to_sort": []}
    out = verdict.outcome(first[item], second and second[item], second is not None)
    if out in ("PASS", "CARD") and ("V", "unsure") in {f[:2] for f in counted[item]}:
        out = "DOUBT"  # the measuring tool refuses the tree, so no judge saw its numbers
    said = [(who, *f) for who, j in judges.items() for f in j["findings"]]
    said += [("measured", *f) for f in counted[item]]
    severe = [f for f in said if f[2] in verdict.SEVERE]
    return row | {"outcome": WORD[out], "findings": said, "to_sort": severe}


def result(run, trees, counted):
    first = verdict.read(run, "first")
    again = refused(counted, first)
    second = verdict.read(run, "second") if again else {}
    rows = [settle(t, counted, first, second if t["item"] in again else None) for t in trees]
    with open(run + "/result.json", "w") as f:
        json.dump(rows, f, indent=1)
    with open(run + "/RESULT.md", "w") as f:
        for word in (*WORD.values(), "not judged"):
            got = [r for r in rows if r["outcome"] == word]
            f.write(f"\n## {word}: {len(got)}\n\n")
            for r in got:
                said = "; ".join(f"{who}: {c}:{s}:{text}" for who, c, s, text in r["findings"])
                f.write(f"- {r['item']} {r['common']} (*{r['scientific']}*): {said or 'no fault'}\n")
    print({w: sum(r["outcome"] == w for r in rows) for w in {r["outcome"] for r in rows}})


def main(step, run):
    trees = load(run + "/trees.json")
    if step == "facts":
        for t in trees:
            if not os.path.exists(f"{run}/packs/{t['item']}/checked.json"):
                age = f", sold at {bundle.date(t)[0]:g} years" if t.get("families") else ""
                print(f"{t['item']} {t['scientific']} ({t['common']}){age}")
        return
    for t in trees:
        if lacking(run, t):
            print("left out:", t["item"], "lacks", ", ".join(lacking(run, t)))
    ready = [t for t in trees if not lacking(run, t)]
    counted = {t["item"]: measured(run, t) for t in ready}
    if step == "first":
        bundle.lay_out(run, "first", ready)
    elif step == "second":
        again = refused(counted, verdict.read(run, "first"))
        bundle.lay_out(run, "second", [t for t in ready if t["item"] in again])
    elif step == "result":
        result(run, trees, counted)
    else:
        raise SystemExit(__doc__)


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit(__doc__)
    main(*sys.argv[1:])
