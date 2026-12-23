"""The recommended process on the confirmation items, and its predictions for the owner's trees.

  python3 -I confirm.py <key2.json> <drawn2> <run dir> [predictions.json]
"""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import rules, score

key_path, drawn, run = sys.argv[1:4]
key = json.load(open(key_path))
packs = {k["species"]: json.load(open(f"{score.HERE}/raw/packs/{k['species']:03d}/checked.json")) for k in key}
counted = {k["item"]: rules.judge(packs[k["species"]], json.load(open(f"{drawn}/{k['item']}/numbers.json")), k["claimed_age"], k["claimed_phase"]) for k in key}
numbers = {i: rules.verdict(f) for i, f in counted.items()}


def process(first, second):
    """Astra and the numbers; Opus looks again at what they refuse."""
    out = {}
    for i in first:
        a = "REFUSE" if numbers[i] == "REFUSE" else first[i]["coded"]
        out[i] = a if a != "REFUSE" else "REFUSE" if second[i]["coded"] in ("REFUSE", "CARD") else "DOUBT"
    return out


if __name__ == "__main__":
    said = {(a, j): score.read(run, a, j) for a in ("informed", "nophotos") for j in ("astra", "opus", "neon") if os.path.exists(f"{run}/answers/{a}.{j}.0.txt")}
    test = [k for k in key if k["set"] == "confirm"]
    show = lambda name, v, f=None: print(score.line(name, score.table(test, v, f)))
    show("numbers alone", numbers, counted)
    for (a, j), got in said.items():
        show(f"{a} {j}", {i: x["coded"] for i, x in got.items()}, {i: x["findings"] for i, x in got.items()})
    show("nearest design, frozen", {i: score.worst(x["coded"], "REFUSE" if numbers[i] == "REFUSE" else "PASS") for i, x in said["informed", "astra"].items()})
    final = process(said["nophotos", "astra"], said["nophotos", "opus"])
    show("recommended process", final)
    for k in key:
        i = k["item"]
        print(k["set"], k["species"], k["strength"] or "-", k["truth"][:50], "|", final[i], "| Astra", said["nophotos", "astra"][i]["text"][:260], "| Opus", said["nophotos", "opus"][i]["coded"])
    if len(sys.argv) > 4:
        json.dump({k["item"]: final[k["item"]] for k in key if k["set"] == "owner"}, open(sys.argv[4], "w"), indent=1)
