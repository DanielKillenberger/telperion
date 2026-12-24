"""The tries behind an engine gap: grown through `tune`, one row at a time, and read back."""

import json
import math
import os
import re
import subprocess as sp

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


def load(path):
    with open(path) as f:
        return json.load(f)


def bound(text):
    return float(text.replace("\u2212", "-").replace("\u221e", "inf"))


def catalogue(root=REPO):
    """Every row of docs/parameters.md that has bounds: them, whether it counts,
    whether the drawing reads it, and what puts it to sleep."""
    with open(root + "/docs/parameters.md") as f:
        parts = re.split(r"^### `(/[^`]+)`$", f.read(), flags=re.M)
    out = {}
    for name, text in zip(parts[1::2], parts[2::2]):
        kind = re.search(r"^- (count)?[^\[\n]*\[([^,\]]+), ([^\]]+)\]", text, re.M)
        asleep = re.search(r"^- dormant: (.*)", text, re.M)
        out[name] = kind and {
            "bounds": (bound(kind[2]), bound(kind[3])),
            "count": bool(kind[1]),
            "drawn": bool(re.search(r"^- read by [^;\n]*draw", text, re.M)),
            "dormant": asleep and asleep[1],
        }
    return out


def points(row):
    """Both ends and two values between, spaced by ratio where the row spans
    decades, whole where it counts. A row without an upper bound has none."""
    low, high = row["bounds"]
    if math.isinf(high):
        return []
    if low > 0 and high / low > 100:
        between = [low * (high / low) ** k for k in (0.25, 0.75)]
    else:
        between = [low + (high - low) * k for k in (0.25, 0.75)]
    values = [low, *between, high]
    return sorted({round(v) for v in values}) if row["count"] else values


def grow(gap, root=REPO):
    """One iteration a point from `from`, noted in the gap. Only the ends are drawn."""
    rows = catalogue(root)
    for entry in gap["rows"]:
        row = rows.get(entry["row"])
        if entry.get("tries") or not row:
            continue
        entry["tries"] = []
        for value in points(row):
            command = [root + "/target/ci/tune", "patch", gap["session"], "--from", str(gap["from"])]
            command += ["--set", f"{entry['row']}={value!r}", "--note", "engine gap: " + gap["title"]]
            command += ["--source", entry["source"]] if entry.get("source") else []
            command += [] if value in row["bounds"] else ["--metrics-only"]
            said = json.loads(sp.run(command, capture_output=True, text=True, cwd=root).stdout or "{}")
            # A build the generator refuses is kept as an iteration too.
            number = said.get("iter", (said.get("error") or {}).get("iter"))
            if number is None:
                print(entry["row"], value, "not tried:", said, flush=True)
                continue
            entry["tries"].append(number)
            print(entry["row"], value, "iteration", number, "" if said.get("ok") else "refused", flush=True)


def session(gap, root):
    return f"{root}/.tune/{gap['session']}"


def view(gap):
    """The picture that shows the fault: the sheet, or a closer view from `tune eval`."""
    return gap.get("view", "sheet.png")


def iteration(gap, root, n):
    """(rows set, metrics, folder) of one iteration; none where it does not exist."""
    folder = f"{session(gap, root)}/iter/{n}"
    if not os.path.exists(folder + "/metrics.json"):
        return None
    return load(folder + "/patch.json"), load(folder + "/metrics.json"), folder


def shape(metrics):
    return [seed.get("geometry") for _, seed in sorted(metrics.get("seeds", {}).items())]


def tried(gap, root, entry, row):
    """(defect or none, what is missing) of one row's tries."""
    name, (low, high) = entry["row"], row["bounds"]
    if not points(row):
        return None, [f"{name}: has no upper bound, so no try can stand at its end"]
    base = iteration(gap, root, gap["from"])[1]
    grown, refused, lacks = {}, set(), []
    for n in entry.get("tries", []):
        found = iteration(gap, root, n)
        if not found:
            return None, [f"{name}: iteration {n} does not exist"]
        patch, metrics, folder = found
        if patch.get("parent") != gap["from"] or list(patch.get("set", {})) != [name]:
            return None, [f"{name}: iteration {n} is not this row alone, set from iteration {gap['from']}"]
        if metrics["generator"] != base["generator"]:
            return None, [
                f"{name}: iteration {n} and the start were measured by two generators; `tune eval` both"
            ]
        value = patch["set"][name]
        if metrics["status"] != "ok":
            refused.add(value)
            continue
        grown[value] = shape(metrics)
        if None in grown[value] + shape(base):
            return None, [
                f"{name}: measured before `tune` kept the shape; `tune eval` iterations {gap['from']} and {n}"
            ]
        if value in (low, high) and not os.path.exists(folder + "/sheet.png"):
            lacks.append(f"{name}: the try at {value:g} has no picture")
    defect, missing = proven(name, row, entry, shape(base), grown, refused)
    return (None, lacks + missing) if lacks else (defect, missing)


def proven(name, row, entry, start, grown, refused):
    """(defect or none, what is missing) from the shape at the start and at each value tried.
    workers/mcp/src/rules.ts holds the same rule; cases.json is run against both."""
    if not grown:
        return None, [f"{name}: no try that grew"]
    low, high = row["bounds"]
    known = grown.keys() | refused
    lacks = [f"{name}: no try at {v:g}" for v in (low, high) if v not in known]
    if len([v for v in known if low < v < high]) < len(points(row)) - 2:
        lacks.append(f"{name}: fewer than two tries between its ends")
    return (None, lacks) if lacks else effect(name, row, entry, start, grown)


def effect(name, row, entry, start, grown):
    """(defect or none, what is missing), from whether the values tried change the tree's shape."""
    if all(s == start for s in grown.values()):
        if row["drawn"]:
            seen = (
                []
                if entry.get("seen")
                else [
                    f"{name}: the shape stays; say in `seen` what changed in the pictures, or report it as a defect"
                ]
            )
            return None, seen
        if row["dormant"] and not entry.get("awake"):
            return None, [
                f"{name}: changes nothing and may be asleep ({row['dormant']}); "
                "wake it, or say in `awake` why it is not"
            ]
        return f"{name} changes nothing between its bounds, though a stage is said to read it", []
    if len({json.dumps(s) for s in grown.values()}) < len(grown) and not entry.get("flat"):
        return None, [
            f"{name}: two of its values give the same tree; say in `flat` why that is right, "
            "or report it as a defect"
        ]
    return None, []
