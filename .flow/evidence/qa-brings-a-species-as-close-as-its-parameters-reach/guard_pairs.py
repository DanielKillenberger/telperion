"""The ten pairs of GUARD-TEST.md as <run>/closer.json, for scripts/tree-check/closer.py.

  guard_pairs.py <families> <the owner's page> <run>

<families> holds s_<item>.json of the pilot species as grown on species/pilot-ten-approved."""

import json
import os
import random
import sys

FAMILIES, PAGE, RUN = sys.argv[1:]
FORM, BARK = "/traits/form/", "/material/"
# item: (common, scientific, age, photographs of the page by view, the one thing spoiled, its rows)
SPOILED = {
    "185": ("Teak", "Tectona grandis", 60, ("072", "078", None), "one bare leader without limbs in place of a forked crown",
            {FORM + "whorlStrength": 1, FORM + "apicalControl": 0.9, FORM + "acrotonyStart": 0.95, FORM + "sympodialAbort": 0}),
    "066": ("Umbrella thorn acacia", "Vachellia tortilis", 60, ("051", "057", "066"), "one straight pole in place of low, leaning stems",
            {FORM + "basalDecumbency": 0, FORM + "wanderRadPerM": 0, FORM + "wanderHi": 0, FORM + "basitony": 0, FORM + "basalBudRelease": 0,
             FORM + "apicalControl": 0.9, FORM + "sympodialAbort": 0, FORM + "crownArrest": 0, FORM + "tropism": 1.5}),
    "111": ("Small-leaved lime", "Tilia cordata", 70, ("031", "041", "045"), "leaves a third as long and further apart, shoots like a conifer's",
            {"/skeleton/twigs/twig/internodeLength": 0.032, "/element/length": 0.026, "/element/width": 0.024, "/element/connectorLength": 0.011}),
    "196": ("Pará rubber tree", "Hevea brasiliensis", 52, ("108", "113", "118"), "leaves that stand up in place of hanging",
            {"/canopy/upward": 1, "/canopy/rachisArch": 0.5, "/element/curl": 0.25, FORM + "twigDroopHi": -2}),
    "086": ("Crape myrtle", "Lagerstroemia indica", 23, ("127", "132", "137"), "the dark, furrowed bark of the lime in place of smooth pale bark",
            "111"),
}
UNCHANGED = {
    "071": ("Ghost gum", "Corymbia aparrerinja", 60, ("004", "009", "021")),
    "022": ("Common hawthorn", "Crataegus monogyna", 58, ("190", "195", "204")),
    "009": ("American witch hazel", "Hamamelis virginiana", 49, ("157", None, "166")),
    "090": ("Red frangipani", "Plumeria rubra", 31, ("142", "147", "152")),
    "174": ("Chinese windmill palm", "Trachycarpus fortunei", 17, ("176", "181", None)),
}
POINTS = ("trunk", "forking", "crown and limbs", "bark", "leaves and how they hang", "flowers and fruit")


BARKS = ("bark", "mature", "fissure", "crest", "furrow", "plate", "ridge", "cavity", "depth", "roughness")


def bark(item):
    """The rows of another species' bark."""
    return {BARK + k: v for k, v in family(item, 1)["material"].items() if k.startswith(BARKS)}


def family(item, age, rows=None):
    with open(f"{FAMILIES}/s_{item}.json") as f:
        # changes.json holds whole numbers as 20.0, which the generator refuses for a count.
        out = json.load(f, parse_float=lambda x: int(float(x)) if float(x).is_integer() else float(x))
    out["age"] = age
    for row, value in (rows or {}).items():
        *groups, key = row.strip("/").split("/")
        at = out
        for g in groups:
            at = at[g]
        assert key in at, row
        at[key] = value
    return out


def captions():
    with open(PAGE + "/index.html") as f:
        text = f.read()
    page, _ = json.JSONDecoder().raw_decode(text[text.index("const P=") + 8 :])
    return {p["left"]["src"]: p["left"]["cap"].removeprefix("Real: ") for p in page}


def main():
    rng, told, out = random.Random(2412), captions(), []
    for item, (common, scientific, age, photographs, *spoiled) in (SPOILED | UNCHANGED).items():
        plain, seed = family(item, age), family(item, age)["skeleton"]["seed"]
        seeds = [[seed, seed + 100, seed + 200], [seed + 300, seed + 400, seed + 500]]
        pair = {"item": item, "scientific": scientific, "common": common, "points": POINTS, "before": plain}
        if spoiled:
            name, rows = spoiled
            rows = bark(rows) if isinstance(rows, str) else rows
            pair |= {"after": family(item, age, rows), "seeds": seeds[0], "spoiled": name}
        else:
            rng.shuffle(seeds)
            pair |= {"after": plain, "seeds": seeds[0], "seeds_after": seeds[1]}
        pair["photographs"] = {
            view: {"file": f"{PAGE}/i/{n}.jpg", "caption": told[f"i/{n}.jpg"]}
            for view, n in zip(("whole", "trunk", "leaves"), photographs)
            if n
        }
        out.append(pair)
    os.makedirs(RUN, exist_ok=True)
    with open(RUN + "/closer.json", "w") as f:
        json.dump(out, f)


main()
