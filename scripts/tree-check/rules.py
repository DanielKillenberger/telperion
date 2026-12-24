"""Numbers against a species' reference pack. No model is asked.

  python3 -I rules.py <pack.json> <numbers.json> <claimed age> <claimed phase>
Each finding is (letter, severity, text) with the letters of rubric.md. A range is the widest
one its sources give; an end of a range that no quote supports is dropped first.
"""

import json, os, re, statistics, sys
from urllib.parse import urlparse

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from refs import least, supported

ALIKE = ("height_m", "crown_width_m", "crown_base_m", "leaf_area_m2", "leaves")
RARE = re.compile(r"record|maximum|rare|exception|old-growth|largest|ancient|upper", re.I)


def ranges(pack):
    """Per measure: (lowest low, highest ordinary high, highest high of any source, number of sites)."""
    out = {}
    for f in pack["facts"]:
        if f.get("quote_found") is False:
            continue
        low, high = (f.get(k) if f.get(k) and supported(f[k], f["quote"]) else None for k in ("low", "high"))
        if least(f):
            low, high = high or low, None
        rare = bool(RARE.search(f.get("context", "")))
        a = out.setdefault(f["what"], [[], [], [], set()])
        if low or high:
            a[3].add(urlparse(f["url"]).hostname)
        if low and not rare:
            a[0].append(low)
        if high and not rare:
            a[1].append(high)
        if high or low:
            a[2].append(high or 1e9)  # "or more" sets no upper end
    return {
        k: (
            min(a[0], default=None),
            max(a[1], default=None),
            (lambda t: None if t is None or t >= 1e9 else t)(max(a[2], default=None)),
            len(a[3]),
        )
        for k, a in out.items()
    }


def months(pack):
    """Flowering months for the northern year the pictures show."""
    out = set()
    for f in pack["facts"]:
        if f["what"] == "flower_time" and f.get("quote_found") is not False:
            out |= {(m + 5) % 12 + 1 if f.get("hemisphere") == "south" else m for m in f.get("months", [])}
    return out


def month(phase):
    return int((phase * 365.25 - 10.5) % 365.25 // 30.44) + 1


def several_stems(n):
    """Whether a plant may stand on more than one stem. Its trunk thickness is then
    not proven: `species_measure` leaves out stems that began as side shoots at the
    ground (R8 of the spec "A grown tree's leaves sit the way its species says")."""
    return bool(n["basal_shoots"]) or any((s.get("stems") or 1) != 1 for s in n["seeds"])


def beyond(letter, what, value, unit, span, over, under, check_low=True):
    """A value outside its range by a ratio is a fault when two sites give the range or
    when it is outside by twice as much; else it is a question. A short tree may only be young.
    workers/mcp/src/rules.ts holds the same rule; cases.json is run against both."""
    low, high, top, sites = span
    k, out = 100 if unit == "cm" else 1, []
    if value and top and value > over * top:
        out.append(
            (
                letter,
                "major" if sites > 1 or value > 2 * over * top else "unsure",
                f"{what} {value * k:.3g} {unit}, no source above {top * k:.3g} {unit}",
            )
        )
    elif value and high and value > (1 + over) / 2 * high:
        out.append((letter, "unsure", f"{what} {value * k:.3g} {unit}, usually up to {high * k:.3g} {unit}"))
    if value and low and check_low and value < under * low:
        out.append(
            (
                letter,
                "major" if value < 0.7 * under * low else "unsure",
                f"{what} {value * k:.3g} {unit}, sources give {low * k:.3g} {unit} and more",
            )
        )
    return out


def specimens(seeds):
    """Whether the specimens are three trees of one kind; shared with rules.ts as `beyond` is."""
    if any(s["height_m"] is None for s in seeds):
        out = [("V", "unsure", "the measuring tool refuses this tree")]
    elif len({tuple(s[k] for k in ALIKE) for s in seeds}) < len(seeds):
        out = [("V", "fatal", "two seeds grow one and the same tree")]
    else:
        out = []
    for k in ("height_m", "crown_width_m"):
        v = [s[k] or 0 for s in seeds]
        middle = statistics.median(v)
        if middle and any(x < 0.55 * middle or x > 1.8 * middle for x in v):
            out.append(
                ("V", "major", f"one seed is far from the others: {k} " + ", ".join(f"{x:.1f}" for x in v))
            )
    return out


def judge(pack, n, age, phase):
    r, out = ranges(pack), []
    facts = [f for f in pack["facts"] if f.get("quote_found") is not False]
    mid = lambda k: statistics.median([s[k] for s in n["seeds"] if s.get(k)] or [0])
    add = lambda letter, severity, text: out.append((letter, severity, text))
    h, w, d = mid("height_m"), mid("crown_width_m"), mid("dbh_m")
    none = (None, None, None, 0)
    grown = age >= 40 or (r.get("height_m", none)[1] or 99) < 6 and age >= 8

    out += beyond("S", "height", h, "m", r.get("height_m", none), 1.25, 0.5, grown)
    out += beyond("H", "spread", w, "m", r.get("spread_m", none), 1.6, 0.4, grown)
    if not several_stems(n):
        out += beyond("S", "trunk", d, "m", r.get("trunk_diameter_m", none), 1.5, 0, False)
    # The length measured is one blade or one leaflet; leaves just out of the bud are small.
    key = "leaflet_length_m" if n["leaflets"] > 1 else "leaf_length_m"
    out += beyond("Z", "leaf", mid("leaf_length_m"), "cm", r.get(key, none), 1.5, 0.5, 0.42 < phase < 0.85)
    form = " ".join(f"{f.get('value', '')} {f['quote']}" for f in facts if f["what"] == "leaf_form").lower()
    parted = bool(re.search(r"pinnate(?!ly (?:lobed|veined|cut))|compound|leaflet", form)) and not re.search(
        r"\bsimple\b", form
    )
    whole = bool(re.search(r"\bsimple\b", form)) and not re.search(r"compound|leaflet", form)
    if parted and n["leaflets"] == 1:
        add("L", "major", "simple leaves, sources say compound")
    if whole and n["leaflets"] > 2:
        add("L", "major", f"{n['leaflets']:.0f} leaflets, sources say a simple leaf")
    m = month(phase)
    due = months(pack)
    look = " ".join(f"{f.get('value', '')} {f['quote']}" for f in facts if f["what"] == "flower_look").lower()
    showy = look and not re.search(
        r"catkin|inconspicuous|insignificant|not showy|cone|tiny|small green", look
    )
    # The generator draws fruit with the flower rows, so a count above zero says nothing about the month.
    if m in due and showy and not n["florets"]:
        add(
            "F",
            "major" if n["florets"] == 0 and len(due) <= 3 else "unsure",
            f"no flowers in month {m}, when sources say it flowers",
        )
    apart = abs(phase - n["display_phase"]) % 1
    if min(apart, 1 - apart) > 0.06:
        add("F", "major", "the date shown is not the date claimed")
    out += specimens(n["seeds"])
    return out


def verdict(findings):
    s = {f[1] for f in findings}
    return "REFUSE" if s & {"fatal", "major"} else "DOUBT" if "unsure" in s else "PASS"


if __name__ == "__main__":
    found = judge(
        json.load(open(sys.argv[1])), json.load(open(sys.argv[2])), float(sys.argv[3]), float(sys.argv[4])
    )
    print(verdict(found), json.dumps(found))
