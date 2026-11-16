"""fn-372 stage 2 checks, STAGES.md P5a, P5b and P4. Plain asserts.

    python3 checks.py            # all
    python3 checks.py p5a|p5b|p4
"""
import math
import os
import sys

import topdown as td

HERE = os.path.dirname(os.path.abspath(__file__))
TREES = ("oak", "spruce", "madeup")
FINAL = 300
SEED = 1


def traits_of(name):
    return td.load_traits(os.path.join(HERE, f"{name}.traits"))


def check_p5a():
    """The tree to year y equals the tree to 300 cut back to y, every y."""
    for name in TREES:
        traits = traits_of(name)
        full = td.grow(traits, SEED, FINAL)
        for y in range(1, FINAL + 1):
            assert td.grow(traits, SEED, y) == full[:y], (name, y)
        print(f"P5a {name}: years 1..{FINAL} equal number for number")


def check_p5b():
    """A limb alone equals the limb in the tree: limb 0 and the newest limb
    at every year, and every limb at years 40, 120 and 300."""
    for name in TREES:
        traits = traits_of(name)
        full = td.grow(traits, SEED, FINAL)
        asked = 0
        for y in range(1, FINAL + 1):
            rows = full[y - 1][1]
            addresses = {0, len(rows) - 1} if rows else set()
            if y in (40, 120, 300):
                addresses = set(range(len(rows)))
            for a in sorted(addresses):
                assert td.limb_alone(traits, SEED, a, y) == rows[a], (name, a, y)
                asked += 1
        print(f"P5b {name}: {asked} limb-years computed alone, all equal")


def finite(history):
    for row, limbs in history:
        for x in row:
            if not math.isfinite(x):
                return False
        for limb in limbs:
            for x in limb:
                if not math.isfinite(float(x)):
                    return False
    return True


def scaled(traits, key, factor):
    out = dict(traits)
    value = traits[key]
    if isinstance(value, list):
        out[key] = [(age, n * factor) for age, n in value]
    else:
        out[key] = value * factor
    return out


def at(history, age, field):
    return history[age - 1][0][td.TREE_FIELDS.index(field)]


# STAGES.md P4: trait, the outputs it must move, and their sign for x1.3.
DIRECTIONS = {
    "h_max": [("height", +1)],
    "sigma": [("trunk_diameter", +1)],
    "c": [("leaf", -1), ("trunk_diameter", -1)],
    "wood_e": [("max_limb_length", +1)],
    "wood_rho": [("max_limb_length", -1)],
    "s0": [("height", +1)],  # checked at 40 only; the limit below
}
P4_AGES = (40, 120, 300)
SHOWN = ("height", "trunk_diameter", "crown_radius", "leaf")


def check_p4():
    traits = traits_of("oak")
    base = td.grow(traits, SEED, FINAL)
    failures, rows = [], []
    for key in traits:
        for factor in (0.7, 1.3):
            t = scaled(traits, key, factor)
            history = td.grow(t, SEED, FINAL)
            assert finite(history), (key, factor)
            rows.append((key, factor, [at(history, 120, f) / at(base, 120, f) - 1.0
                                       for f in SHOWN]))
            sign = 1 if factor > 1 else -1
            for field, want in DIRECTIONS.get(key, []):
                ages = (40,) if key == "s0" else P4_AGES
                for age in ages:
                    change = at(history, age, field) - at(base, age, field)
                    if change * want * sign <= 0:
                        failures.append((key, factor, field, age, change))
    limit = td.height(scaled(traits, "s0", 1.3), 1.0, 1e6)
    same_limit = limit == traits["h_max"]
    print("P4 oak, relative change at age 120")
    print(f"{'trait':>16} {'x':>4} " + " ".join(f"{f:>15}" for f in SHOWN))
    for key, factor, changes in rows:
        print(f"{key:>16} {factor:>4} " + " ".join(f"{c:>+15.3f}" for c in changes))
    print(f"P4 s0 x1.3: height at t=1e6 is {limit!r}, H_max {traits['h_max']!r}")
    for f in failures:
        print("P4 direction failed: trait %s x%s, %s at %d moved %+.6g" % f)
    made = td.grow(traits_of("madeup"), SEED, FINAL)
    assert finite(made), "madeup"
    print("P4 madeup: finite at every year")
    print(f"P4 all outputs finite; {len(failures)} direction failures")
    assert same_limit
    assert not failures, failures


def report_p2():
    """STAGES.md P2 by its wording; printed, not asserted (a miss is a finding)."""
    fields = {"height": "height", "trunk": "trunk_diameter", "crown": "crown_radius"}
    for name in ("oak", "spruce"):
        path = os.path.join(HERE, f"{name}.traits")
        history, ranges = td.grow(td.load_traits(path), SEED, FINAL), td.load_ranges(path)
        for quantity, field in fields.items():
            for age in td.AGES:
                if f"{quantity}_{age}" not in ranges:
                    continue
                lo, hi = ranges[f"{quantity}_{age}"][0]
                value = at(history, age, field)
                edge = lo if value < lo else hi
                off = 0.0 if lo <= value <= hi else abs(value - edge) / edge
                verdict = "pass" if off == 0 else ("FAIL" if off > 0.3 else "miss")
                print(f"P2 {name} {quantity} {age}: {value:.2f} [{lo:g}-{hi:g}]"
                      f" {verdict} {off * 100:.1f}%")


def main(argv):
    which = argv[1:] or ["p2", "p5a", "p5b", "p4"]
    checks = {"p2": report_p2, "p5a": check_p5a, "p5b": check_p5b, "p4": check_p4}
    for name in which:
        checks[name]()


if __name__ == "__main__":
    main(sys.argv)
