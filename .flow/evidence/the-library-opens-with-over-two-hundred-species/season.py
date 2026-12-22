"""The season each species is shown in, as rows. Until #307 a tree stood at its own
mid-bloom; hydrate now stands every older family at midsummer, past its flowers.
Phases are shares of a year from midwinter (0.33 is late April, 0.5 late June); in
the southern hemisphere and the tropics they count from the local winter.
  python3 -I season.py <hydrated dir> <out dir>"""
import glob
import json
import os
import sys

LEAFY, BARE = 0.18, 0.31
# index: (mid-bloom shown, budburst); deciduous species with visible flowers.
BLOOM = {
    9: (.87, .26), 10: (.27, BARE), 11: (.39, LEAFY), 12: (.58, .22), 19: (.41, LEAFY), 21: (.27, BARE),
    22: (.41, LEAFY), 23: (.46, LEAFY), 24: (.48, .2), 26: (.5, .22), 29: (.5, .22), 35: (.5, LEAFY),
    36: (.58, .2), 37: (.62, .26), 39: (.47, .2), 40: (.37, LEAFY), 41: (.42, LEAFY), 45: (.48, LEAFY),
    53: (.48, .22), 62: (.5, .22), 65: (.5, .22), 66: (.5, .22), 67: (.5, .22), 68: (.5, .22), 70: (.5, .22),
    72: (.34, .26), 73: (.27, BARE), 74: (.36, LEAFY), 75: (.34, .22), 76: (.17, BARE), 77: (.24, BARE),
    78: (.27, BARE), 80: (.3, .33), 81: (.35, .29), 82: (.4, .36), 83: (.5, .22), 84: (.45, .22), 85: (.43, LEAFY),
    86: (.6, .26), 87: (.55, .25), 88: (.36, .37), 89: (.39, LEAFY), 90: (.5, .22), 91: (.5, .22), 92: (.22, BARE),
    95: (.38, .26), 114: (.5, .22), 117: (.44, .2), 122: (.44, .22), 183: (.75, .22), 200: (.5, .22),
}


def season(i, f):
    b, years = f["bloom"], f["traits"]["wood"]["leafYears"]
    rows, middle = {}, b["opens"] + b["lasts"] / 2
    if b["seasonAdvance"] >= .8 and b["flowering"] < .2:
        # A year on from its flowers the fruit has fallen: summer shows the same tree.
        rows = {"seasonAdvance": 0, "displayPhase": .5}
    elif b["seasonAdvance"] > .1:
        # In fruit, before the last leaf colours.
        rows = {"seasonAdvance": 0, "displayPhase": round(min(middle + b["seasonAdvance"], .8), 3), "senescence": .8}
    elif i in BLOOM:
        at, bud = BLOOM[i]
        rows = {"seasonAdvance": 0, "displayPhase": at, "opens": round(at - b["lasts"] / 2, 3), "budburst": bud}
        if i in (72, 92):
            rows["lateralFlowering"] = .05
        elif bud >= .29 and i not in (82, 88):
            # Flowers before leaves stand on last year's wood, not on shoots still in bud.
            rows["lateralFlowering"] = .12
        if i == 9:
            rows |= {"senescence": .72}
    elif b["flowering"] > 0 and years >= 1.4:
        rows = {"displayPhase": round(middle, 3)}
    return {"/bloom/" + k: v for k, v in rows.items() if b[k] != v}


if __name__ == "__main__":
    source, out = sys.argv[1:3]
    moved = 0
    for path in sorted(glob.glob(source + "/s_*.json")):
        name = os.path.basename(path)
        family = json.load(open(path))
        rows = season(int(name[2:5]), family)
        moved += bool(rows)
        for row, value in rows.items():
            family["bloom"][row.split("/")[2]] = value
        json.dump(family, open(out + "/" + name, "w"))
    print(moved, "families moved to their season")
