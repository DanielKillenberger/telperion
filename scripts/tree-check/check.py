"""The quality check of trees, step by step over one run folder. No model is called
here: the caller starts the judges and stores their answers (README.md).

  python3 -I check.py facts  <run>            the trees that still lack a facts pack
  python3 -I check.py judge  <run>            the pictures and prompts for both judges
  python3 -I check.py faults <run> [earlier]  <run>/faults.json, for sorting.md, after the
                                              faults of the species' earlier round
  python3 -I check.py result <run>            <run>/RESULT.md: at reach, or not finished
  python3 -I check.py gaps   <page> <run>...  one page of the engine's gaps over all species
"""

import datetime
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import answers
import bundle
import faults
import rules
from gap import specs

JUDGES = ("first", "second")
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


def facts(run, trees):
    for t in trees:
        if not os.path.exists(f"{run}/packs/{t['item']}/checked.json"):
            age = f", sold at {bundle.date(t)[0]:g} years" if t.get("families") else ""
            print(f"{t['item']} {t['scientific']} ({t['common']}){age}")


def judge(run, trees):
    for t in trees:
        if lacking(run, t):
            print("left out:", t["item"], "lacks", ", ".join(lacking(run, t)))
    ready = [t for t in trees if not lacking(run, t)]
    for step in JUDGES:
        bundle.lay_out(run, step, ready)


def collect(run, trees, earlier=None):
    """Writes faults.json, once: what stands in it afterwards is the sorter's work."""
    path = run + "/faults.json"
    if os.path.exists(path):
        raise SystemExit(f"{path} is there already and may hold endings; nothing written")
    before = {e["scientific"]: e for e in load(earlier + "/faults.json")} if earlier else {}
    seen = {step: answers.read(run, step) for step in JUDGES}
    entries = []
    for t in trees:
        found = {f"{step} judge": seen[step].get(t["item"]) for step in JUDGES}
        said = None
        if None not in found.values() and not lacking(run, t):
            found["measured"] = measured(run, t)
            said = [(who, *f) for who, all_found in found.items() for f in all_found]
        entries.append(faults.collect(t, said, before.get(t["scientific"])))
    with open(path, "w") as f:
        json.dump(entries, f, indent=1)
    print(f"{path}: {sum(not f.get('ending') and not f.get('same_as') for e in entries for f in e['faults'])} faults to sort")


def result(run):
    text, words = faults.result(load(run + "/faults.json"), specs(), run)
    with open(run + "/RESULT.md", "w") as f:
        f.write(text)
    print(words)


def gaps(page, *runs):
    today = f"{datetime.date.today():%-d %b %Y}"
    text = faults.gaps([(run, load(run + "/faults.json")) for run in runs], specs(), today)
    with open(page, "w") as f:
        f.write(text)


def main(step, run, *more):
    if step == "result":
        result(run)
    elif step == "gaps" and more:
        gaps(run, *more)
    elif step == "facts":
        facts(run, load(run + "/trees.json"))
    elif step == "judge":
        judge(run, load(run + "/trees.json"))
    elif step == "faults" and len(more) < 2:
        collect(run, load(run + "/trees.json"), *more)
    else:
        raise SystemExit(__doc__)


if __name__ == "__main__":
    if len(sys.argv) < 3:
        raise SystemExit(__doc__)
    main(*sys.argv[1:])
