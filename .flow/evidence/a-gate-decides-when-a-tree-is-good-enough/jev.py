"""Jev, twice: on the pictures themselves, and as the decider over other judges' findings.

  python3 -I jev.py pictures <items.json> <drawn dir> <out.json> [--set main]
  python3 -I jev.py decide <findings.json> <out.json>       findings.json: name -> text
TYPESAFE_API_KEY is read from the environment and never written anywhere. Pictures need the
service's prototype image switch. Raw answers are kept, thresholds are the scorer's business.
"""
import base64, json, os, subprocess as sp, sys, tempfile, time, urllib.error, urllib.request
from concurrent.futures import ThreadPoolExecutor
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import bundle

FAULTS = {
    "H": "the crown outline, the branching or the height where branches start is wrong for the species",
    "S": "the height, spread or trunk thickness is wrong for the species at the age it is sold as",
    "L": "the form of the leaves is wrong for the species: shape, simple or compound, number of leaflets, needles or blades",
    "Z": "the leaves are clearly too large or too small for the species",
    "C": "the colour of leaves, flowers or bark is wrong for the species at the date shown",
    "F": "flowers or fruit have the wrong form or amount, or are missing or present at the wrong date",
    "B": "the bark, the trunk, the foot of the trunk or the surface roots are wrong for the species",
    "A": "parts of the tree float in the air, are missing, or pass through one another",
    "I": "the drawing shows another species than the name says",
    "V": "one of the three specimens is a bad tree, or the specimens are copies of one tree",
    "P": "the library card shows the tree misleadingly, or shows another tree",
}


def ask(state, questions, assets=None):
    body = {"model": "jev-latest", "state": state, "questions": questions} | ({"assets": assets} if assets else {})
    head = {"Authorization": "Bearer " + os.environ["TYPESAFE_API_KEY"], "Content-Type": "application/json"} | ({"TypeSafe-Danger-Zone-Images": "true"} if assets else {})
    for wait in (3, 10, 30, 0):
        try:
            start = time.time()
            with urllib.request.urlopen(urllib.request.Request("https://api.typesafe.ai/v1/systemone", json.dumps(body).encode(), head), timeout=120) as r:
                return json.load(r) | {"seconds": round(time.time() - start, 2)}
        except urllib.error.HTTPError as e:
            said = e.read().decode("utf8", "replace")[:300]
            if e.code not in (429, 500, 502, 503) or not wait:
                return {"error": e.code, "said": said}
            time.sleep(wait)


def picture(path, side):
    with tempfile.NamedTemporaryFile(suffix=".jpg") as t:
        sp.run(["magick", path, "-resize", f"{side}x{side}>", "-quality", "85", t.name], check=True)
        return {"type": "image", "format": "jpg", "data_base64": base64.b64encode(open(t.name, "rb").read()).decode()}


def look(item, drawn):
    pack_dir = f"{HERE}/raw/packs/{item['species']:03d}"
    pack = json.load(open(pack_dir + "/checked.json"))
    with tempfile.TemporaryDirectory() as t:
        bundle.photos(pack_dir, t + "/photos.jpg")
        assets = {k + "_picture": picture(p, 1100) for k, p in (("whole", f"{drawn}/{item['item']}/whole.jpg"), ("close", f"{drawn}/{item['item']}/close.jpg"),
                                                                   ("card", f"{drawn}/{item['item']}/card.jpg"), ("photos", t + "/photos.jpg"))}
    state = {"drawn_whole_trees": "whole_picture", "drawn_close_up": "close_picture", "library_card": "card_picture", "photographs_of_the_real_species": "photos_picture",
             "facts": bundle.sheet(pack, item | {"note": None}, "x", json.load(open(f"{drawn}/{item['item']}/numbers.json")))}
    about = "`drawn_whole_trees` and `drawn_close_up` are computer drawings sold under the species name in `facts`; `photographs_of_the_real_species` show the real plant. "
    questions = {k: {"type": "noul", "instructions": about + f"Is it true that {v}? The plain background and the drawing style are not faults."} for k, v in FAULTS.items()}
    questions["good"] = {"type": "noul", "instructions": about + "Would somebody who knows this species accept all three drawn specimens as ordinary individuals of it at the age and date given?"}
    return ask(state, questions, assets)


def decide(text):
    return ask({"report": text}, {"outcome": {"type": "choice", "instructions": "`report` lists what examiners found on one drawn tree that is to be published under a species' name. What should happen to it?",
               "criteria": {"publish": "Nothing found would mislead somebody who knows the species.", "ask a person": "Something found may be serious, but the examiners contradict each other or could not tell.",
                            "do not publish": "At least one finding is serious and well described: publishing the tree as it is would be wrong."}},
               "publish": {"type": "noul", "instructions": "Judging only from `report`, is this tree good enough to publish under the species' name?"}})


if __name__ == "__main__":
    what = sys.argv[1]
    if what == "pictures":
        which = sys.argv[sys.argv.index("--set") + 1].split(",") if "--set" in sys.argv else ["main"]
        items = [i for i in json.load(open(sys.argv[2])) if i["set"] in which]
        with ThreadPoolExecutor(4) as pool:
            got = dict(zip([i["item"] for i in items], pool.map(lambda i: look(i, sys.argv[3]), items)))
        target = sys.argv[4]
    else:
        texts = json.load(open(sys.argv[2]))
        with ThreadPoolExecutor(4) as pool:
            got = dict(zip(texts, pool.map(decide, texts.values())))
        target = sys.argv[3]
    json.dump(got, open(target, "w"), indent=1)
    bad = [k for k, v in got.items() if "error" in v]
    print(len(got), "asked,", len(bad), "failed", got[bad[0]] if bad else "", "tokens", sum(v.get("usage", {}).get("input_tokens", 0) for v in got.values()))
