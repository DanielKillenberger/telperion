"""fn-372 stage 2: the tree and its limbs as numbers, decided from traits.

Laws T1-T4 and L1-L5 of DESIGN.md with the readings of its section 8a.
Throwaway probe; Python 3 standard library only.

    python3 topdown.py run               # oak, spruce, madeup: write .tsv, print tables
    python3 topdown.py table X.traits    # the age table for any trait file
"""
import hashlib
import math
import os
import sys

G = 9.81                                # physical constant, m s-2
GREENHILL = 0.79                        # DESIGN.md s4 T4, column buckling factor
GOLDEN = math.pi * (3.0 - math.sqrt(5.0))  # DESIGN.md s8a.5, the golden angle
AGES = (40, 80, 120, 200, 300)          # DESIGN.md s8 / STAGES.md P2
HERE = os.path.dirname(os.path.abspath(__file__))

LIMB_FIELDS = ("birth_year", "birth_height", "azimuth", "angle", "alive",
               "leaf", "section", "diameter", "length", "reach")
TREE_FIELDS = ("year", "height", "shoot", "leaf", "ground", "crown_radius",
               "lai", "trunk_section", "trunk_diameter", "sigma_mean",
               "limbs_living", "limbs_dead", "limbs_born",
               "max_limb_diameter", "max_limb_length", "leonardo")


# ---------------------------------------------------------------- traits

def parse_value(text):
    if ":" in text:
        pairs = [p.split(":") for p in text.split()]
        return [(float(a), float(n)) for a, n in pairs]
    return float(text)


def load_traits(path):
    traits = {}
    with open(path) as f:
        for line in f:
            line = line.split("#", 1)[0].strip()
            if line:
                key, value = (s.strip() for s in line.split("=", 1))
                traits[key] = parse_value(value)
    return traits


def rings(traits, year):
    """Sapwood rings N at a tree age: the last step whose age is <= year.
    OPEN: the age is the tree's year, for trunk and limbs alike; a step's
    lower bound is inclusive (SURVEY's "100 to 200" puts 200 in either)."""
    n = traits["rings_by_age"][0][1]
    for age, value in traits["rings_by_age"]:
        if year >= age:
            n = value
    return n


def sigma_at(traits, h):
    """Sapwood per leaf at a limb base height h (DESIGN.md s8a.7)."""
    lo, hi = traits["sigma_from"], traits["sigma_to"]
    share = min(1.0, max(0.0, (h - lo) / (hi - lo)))
    return traits["sigma"] * (1.0 + share * (traits["sigma_tall"] - 1.0))


# ------------------------------------------------------------ keyed draws

def draw(seed, address, year):
    """A keyed uniform draw in [-1, 1) from (seed, address, year).
    OPEN: the shape of the spread (uniform here); 0 spread in stage 2."""
    key = f"{seed}:{address}:{year}".encode()
    bits = int.from_bytes(hashlib.blake2b(key, digest_size=8).digest(), "big")
    return 2.0 * bits / 2.0 ** 64 - 1.0


# ------------------------------------------------------------------- laws

def height(traits, v, t):
    """T1 in closed form. OPEN: the closed form is used, so the yearly shoot
    is H(t) - H(t-1), not the discrete v s0 (1 - H/H_max) DESIGN.md writes."""
    h_max = traits["h_max"]
    return h_max * (1.0 - math.exp(-v * traits["s0"] * t / h_max))


def lai(traits):
    """T2: leaf over a square metre of the ground the crown covers."""
    return -math.log(traits["c"]) / traits["k"]


def limb_length(traits, diameter_m):
    """T4: a share of the self-buckling length on the limb's diameter."""
    reach = (traits["wood_e"] / (traits["wood_rho"] * G)) ** (1.0 / 3.0)
    return traits["buckling_share"] * GREENHILL * reach * diameter_m ** (2.0 / 3.0)


def diameter_cm(section_cm2):
    return math.sqrt(4.0 * section_cm2 / math.pi)


# ------------------------------------------------------------------ growth

def new_limb(traits, n, year):
    """L1: limb n (0-based) is born where lpm * H passes n + 1.
    OPEN: s8a.5's running sum is read as floor(lpm * H), and "the leader's
    height then" as the height where the sum passes the whole number,
    (n + 1) / lpm, not the leader's height at the end of the year."""
    return {"birth_year": year, "birth_height": (n + 1) / traits["limbs_per_m"],
            "azimuth": (n * GOLDEN) % (2.0 * math.pi),
            "angle": traits["limb_angle"], "alive": True, "leaf": 0.0,
            "section": 0.0, "diameter": 0.0, "length": 0.0, "reach": 0.0,
            "died": None}


def crown_radius(limbs, shoot):
    """s8a.1: largest reach of a living limb at the end of last year.
    OPEN: a year with no living limb yet (not only year 1) takes its own
    leader shoot."""
    reaches = [b["reach"] for b in limbs if b["alive"]]
    return max(reaches) if reaches else shoot


def share_leaf(traits, seed, limbs, leaf, year, shoot):
    """L2 with s8a.2: weight = last year's reach squared; a newborn's reach
    is this year's leader shoot. Returns sum of sigma * leaf over limbs."""
    living = [(n, b) for n, b in enumerate(limbs) if b["alive"]]
    weights = []
    for n, b in living:
        reach = shoot if b["birth_year"] == year else b["reach"]
        factor = 1.0 + traits["weight_spread"] * draw(seed, ("limb", n), year)
        weights.append(reach * reach * factor)
    total = sum(weights)
    sigma_leaf = 0.0
    for (n, b), w in zip(living, weights):
        b["leaf"] = leaf * w / total
        sigma_leaf += sigma_at(traits, b["birth_height"]) * b["leaf"]
    return sigma_leaf


def thicken(traits, limbs, year):
    """L3: a ring of sigma * leaf / N on each living limb, then T4."""
    n_rings = rings(traits, year)
    for b in limbs:
        if b["alive"]:
            b["section"] += sigma_at(traits, b["birth_height"]) * b["leaf"] / n_rings
            b["diameter"] = diameter_cm(b["section"])
            b["length"] = limb_length(traits, b["diameter"] / 100.0)
            b["reach"] = b["length"] * math.sin(b["angle"])


def kill_overtopped(limbs, year):
    """L5 with s8a.6: a limb dies at the end of a year in which a living limb
    born above it reaches further. OPEN: judged on all limbs at once, on the
    reaches at the end of the year."""
    above = 0.0
    for b in reversed(limbs):   # limbs are in order of birth height
        if not b["alive"]:
            continue
        if above > b["reach"]:
            b["alive"], b["leaf"], b["died"] = False, 0.0, year
        above = max(above, b["reach"])


def dead_present(traits, b, year):
    """OPEN: dead wood is counted for dead_persistence years after its death
    year, the death year included."""
    return b["died"] is not None and year - b["died"] < traits["dead_persistence"]


def grow(traits, seed, final_year):
    """The public entry: per year 1..final_year, (tree numbers, limb rows)."""
    v = 1.0 + traits["vigour_spread"] * draw(seed, "tree", 0)
    limbs, history, trunk = [], [], 0.0
    for year in range(1, final_year + 1):
        h_now = height(traits, v, year)
        shoot = h_now - height(traits, v, year - 1)
        radius = crown_radius(limbs, shoot)
        ground = math.pi * radius * radius
        leaf = lai(traits) * ground
        while len(limbs) < math.floor(traits["limbs_per_m"] * h_now):
            limbs.append(new_limb(traits, len(limbs), year))
        if any(b["alive"] for b in limbs):
            sigma_leaf = share_leaf(traits, seed, limbs, leaf, year, shoot)
        else:   # OPEN: leaf with no limb to carry it sits on the leader at h 0
            sigma_leaf = sigma_at(traits, 0.0) * leaf
        trunk += sigma_leaf / rings(traits, year)
        thicken(traits, limbs, year)
        kill_overtopped(limbs, year)
        history.append((tree_row(traits, year, h_now, shoot, leaf, ground,
                                 radius, trunk, sigma_leaf, limbs),
                        [tuple(b[f] for f in LIMB_FIELDS) for b in limbs]))
    return history


def tree_row(traits, year, h, shoot, leaf, ground, radius, trunk, sigma_leaf, limbs):
    living = [b for b in limbs if b["alive"]]
    big = max(living, key=lambda b: b["diameter"]) if living else None
    limb_sections = sum(b["section"] for b in living)
    return (year, h, shoot, leaf, ground, radius, leaf / ground, trunk,
            diameter_cm(trunk), sigma_leaf / leaf, len(living),
            sum(dead_present(traits, b, year) for b in limbs), len(limbs),
            big["diameter"] if big else 0.0, big["length"] if big else 0.0,
            limb_sections / trunk)


def limb_alone(traits, seed, address, year):
    """P5b: one limb's numbers at a year through the same entry. A limb's
    leaf is its share of the tree's leaf (L2), the tree's leaf comes from the
    largest reach of all limbs (T2, s8a.1) and its death from every limb
    above (L5), so "alone" computes the whole tree to that year."""
    _, rows = grow(traits, seed, year)[-1]
    return rows[address] if address < len(rows) else None


# ----------------------------------------------------------------- output

def load_ranges(traits_path):
    path = os.path.splitext(traits_path)[0] + ".ranges"
    if not os.path.exists(path):
        return {}
    return load_traits(path)


def write_tsv(history, path):
    with open(path, "w") as f:
        f.write("\t".join(TREE_FIELDS) + "\n")
        for row, _ in history:
            f.write("\t".join(repr(x) for x in row) + "\n")


def fmt_range(ranges, key):
    if key not in ranges:
        return ""
    lo, hi = ranges[key][0]
    return f"[{lo:g}]" if lo == hi else f"[{lo:g}-{hi:g}]"


def age_table(name, history, ranges):
    head = (f"{'age':>4} {'height m':>16} {'trunk cm':>16} {'crown r m':>16}"
            f" {'leaf m2':>9} {'LAI':>11} {'limb d cm':>9} {'limb l m':>8}"
            f" {'living':>6} {'dead':>4}")
    lines = [f"== {name}", head]
    for age in AGES:
        if age > len(history):
            continue
        r = dict(zip(TREE_FIELDS, history[age - 1][0]))
        lines.append(
            f"{age:>4} {r['height']:>6.1f} {fmt_range(ranges, f'height_{age}'):>9}"
            f" {r['trunk_diameter']:>6.1f} {fmt_range(ranges, f'trunk_{age}'):>9}"
            f" {r['crown_radius']:>6.2f} {fmt_range(ranges, f'crown_{age}'):>9}"
            f" {r['leaf']:>9.1f} {r['lai']:>4.2f} {fmt_range(ranges, 'lai'):>6}"
            f" {r['max_limb_diameter']:>9.1f} {r['max_limb_length']:>8.2f}"
            f" {r['limbs_living']:>6d} {r['limbs_dead']:>4d}")
    return "\n".join(lines)


def table(path, seed=1, final=300, tsv=None):
    traits = load_traits(path)
    history = grow(traits, seed, final)
    if tsv:
        write_tsv(history, tsv)
    name = os.path.splitext(os.path.basename(path))[0]
    print(age_table(name, history, load_ranges(path)))
    print()
    return history


def main(argv):
    if len(argv) >= 3 and argv[1] == "table":
        table(argv[2])
    elif len(argv) >= 2 and argv[1] == "run":
        for name in ("oak", "spruce", "madeup"):
            table(os.path.join(HERE, f"{name}.traits"),
                  tsv=os.path.join(HERE, f"{name}.tsv"))
    else:
        print(__doc__)


if __name__ == "__main__":
    main(sys.argv)
