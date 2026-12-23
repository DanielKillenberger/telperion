"""Decides whether a fault needs an engine change, and files the spec for it.

  python3 -I gap.py try   <gap.json>   grows each listed row at both ends and at two values between
  python3 -I gap.py check <gap.json>   the answer, and what is missing for a firmer one
  python3 -I gap.py file  <gap.json>   writes the spec, or a line in the spec that has the gap already

The answers: `engine change`; `defect`, a parameter that should act and does not, an
ordinary bug report; `not known`, which files nothing. sorting.md has the rules and the
fields of gap.json. `try` grows through `tune`, so run it inside telperion-heavy.
"""

import datetime
import json
import math
import os
import re
import subprocess as sp
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
SPECS = ".flow/specs"
WRITTEN = ("title", "tree", "fault", "missing", "cause", "organ", "seeds", "acceptance")
NEAREST = 5  # specs that have to be answered by name before a new one is written


def load(path):
    with open(path) as f:
        return json.load(f)


def catalogue(root=REPO):
    """Every row of docs/parameters.md: its bounds, the stages that read it, and what puts it to sleep."""
    with open(root + "/docs/parameters.md") as f:
        parts = re.split(r"^### `(/[^`]+)`$", f.read(), flags=re.M)
    out = {}
    for name, text in zip(parts[1::2], parts[2::2]):
        bounds = re.search(r"^- [^\[\n]*\[([^,\]]+), ([^\]]+)\]", text, re.M)
        read = re.search(r"^- read by ([^;\n]*)", text, re.M)
        asleep = re.search(r"^- dormant: (.*)", text, re.M)
        out[name] = {
            "bounds": [float(b.replace("\u2212", "-").replace("\u221e", "inf")) for b in bounds.groups()]
            if bounds
            else None,
            "drawn": bool(read) and "draw" in read[1],
            "dormant": asleep and asleep[1],
        }
    return out


def session(gap, root):
    return f"{root}/.tune/{gap['session']}"


def points(low, high):
    """Both ends and two values between, spaced by ratio where the row spans decades."""
    if low > 0 and high / low > 100:
        between = [low * (high / low) ** k for k in (0.25, 0.75)]
    else:
        between = [low + (high - low) * k for k in (0.25, 0.75)]
    return [low, *between, high]


def grow(gap, root=REPO):
    """One iteration a point from `from`, noted in the gap. Only the ends are drawn."""
    rows = catalogue(root)
    for entry in gap["rows"]:
        if entry.get("tries") or not (rows.get(entry["row"]) or {}).get("bounds"):
            continue
        low, high = rows[entry["row"]]["bounds"]
        entry["tries"] = []
        for value in points(low, high):
            command = [
                root + "/target/ci/tune",
                "patch",
                gap["session"],
                "--from",
                str(gap["from"]),
                "--set",
                f"{entry['row']}={value!r}",
                "--note",
                "engine gap: " + gap["title"],
            ]
            command += ["--source", entry["source"]] if entry.get("source") else []
            command += [] if value in (low, high) else ["--metrics-only"]
            said = json.loads(sp.run(command, capture_output=True, text=True, cwd=root).stdout or "{}")
            # A build the generator refuses is kept as an iteration too.
            number = said.get("iter", (said.get("error") or {}).get("iter"))
            if number is None:
                raise SystemExit(f"{entry['row']} at {value}: tune kept no iteration: {said}")
            entry["tries"].append(number)
            print(entry["row"], value, "iteration", number, "" if said.get("ok") else "refused", flush=True)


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
    base = iteration(gap, root, gap["from"])
    grown, refused, still = {}, set(), set()
    for n in entry.get("tries", []):
        found = iteration(gap, root, n)
        if not found:
            return None, [f"{name}: iteration {n} does not exist"]
        patch, metrics, folder = found
        if patch.get("parent") != gap["from"] or list(patch.get("set", {})) != [name]:
            return None, [f"{name}: iteration {n} is not this row alone, set from iteration {gap['from']}"]
        value = patch["set"][name]
        if metrics["status"] != "ok":
            refused.add(value)
            continue
        grown[value] = shape(metrics)
        if value in (low, high) and not os.path.exists(folder + "/sheet.png"):
            still.add(value)
    if not grown:
        return None, [f"{name}: no try that grew"]
    lacks = [f"{name}: the try at {v:g} has no picture" for v in still]
    if any(not all(s) for s in grown.values()) or not all(shape(base[1])):
        return None, [f"{name}: the tries carry no `geometry`; measure them with this checkout's tune"]
    ends = [v for v in (low, high) if v not in grown and v not in refused and not math.isinf(v)]
    lacks += [f"{name}: no try at {v:g}" for v in ends]
    if lacks or row["drawn"]:
        return None, lacks
    if all(s == shape(base[1]) for s in grown.values()):
        if row["dormant"] and not entry.get("awake"):
            return None, [
                f"{name}: changes nothing and may be asleep ({row['dormant']}); wake it, or say in `awake` why it is not"
            ]
        return f"{name} changes nothing from {low:g} to {high:g}, though a stage is said to read it", []
    if len({json.dumps(s) for s in grown.values()}) < len(grown) and not entry.get("flat"):
        return None, [
            f"{name}: two of its values give the same tree; say in `flat` why that is right, or report it as a defect"
        ]
    return None, []


def proposal(gap, rows):
    """What the proposed parameter lacks."""
    new = gap.get("proposal") or {}
    lacks = [f"proposal: {k} is missing" for k in ("row", "meaning", "unit") if not new.get(k)]
    if lacks:
        return lacks
    if not re.fullmatch(r"/[a-z]\w*(/\w+)+", new["row"]) or new["row"] in rows:
        lacks.append(f"proposal: {new['row']} is not a new row")
    if not (
        isinstance(new.get("low"), (int, float))
        and isinstance(new.get("high"), (int, float))
        and new["low"] <= 0 < new["high"]
    ):
        lacks.append(
            "proposal: a continuous range from `low` to `high` that holds 0, where the tree is as today"
        )
    species = gap.get("tree", "").split("(")[0].strip().lower()
    if species and species in new["meaning"].lower():
        lacks.append("proposal: it names the species")
    return lacks


def specs(root=REPO):
    """slug -> (path, text) of every spec, open, parked and finished."""
    out = {}
    for folder in (SPECS, SPECS + "/parked", SPECS + "/open"):
        for name in sorted(os.listdir(f"{root}/{folder}")) if os.path.isdir(f"{root}/{folder}") else []:
            if name.endswith(".md"):
                with open(f"{root}/{folder}/{name}") as f:
                    out[name[:-3]] = (f"{folder}/{name}", f.read())
    return out


def nearest(gap, held):
    """The specs whose title and goal share the most, and the rarest, words with the gap."""

    def words(text):
        return {w[:6] for w in re.findall(r"[a-z]{4,}", text.lower())}

    bags = {slug: words(slug + " " + text.split("## Acceptance")[0]) for slug, (_, text) in held.items()}
    asked = words(gap["title"] + " " + gap["missing"] + " " + gap["proposal"]["meaning"])
    weight = {w: math.log(1 + len(bags) / (1 + sum(w in b for b in bags.values()))) for w in asked}
    # A long spec holds many words by chance.
    score = {
        slug: sum(weight[w] for w in asked & bag) / math.sqrt(20 + len(bag)) for slug, bag in bags.items()
    }
    return sorted((s for s in score if score[s] > 0), key=score.get, reverse=True)[:NEAREST]


def unbuilt(path):
    return path.startswith((SPECS + "/open/", SPECS + "/parked/"))


def answer(gap, root=REPO):
    """(answer, what is missing or found, slug of the spec that has the gap already)."""
    rows, lacks, defects, open_tries = catalogue(root), [], [], []
    lacks += [f"{k} is missing" for k in WRITTEN if not gap.get(k)]
    if not re.match(r"[A-Z]:(fatal|major):\S", gap.get("fault", "")):
        lacks.append("fault: only a fatal or major fault, in the judge's words, as `T:major:...`")
    if not gap.get("rows"):
        lacks.append("rows: the parameters that could plausibly do it")
    if not gap.get("session") or iteration(gap, root, gap.get("from")) is None:
        return (
            "not known",
            [*lacks, "session, from: the tune session and the iteration the tries start from"],
            None,
        )
    for entry in gap.get("rows", []):
        row = rows.get(entry["row"])
        if not row or not row["bounds"]:
            lacks.append(f"{entry['row']}: no such row with bounds in docs/parameters.md")
            continue
        if not entry.get("why"):
            lacks.append(f"{entry['row']}: `why` it does not reach the tree is missing")
        defect, missing = tried(gap, root, entry, row)
        defects += [defect] if defect else []
        open_tries += missing
    if defects:
        return "defect", defects + open_tries, None
    lacks += open_tries
    shown = iteration(gap, root, gap.get("picture"))
    if not shown or not os.path.exists(f"{shown[2]}/{view(gap)}"):
        lacks.append(f"picture: the iteration that comes nearest, with its {view(gap)}")
    lacks += proposal(gap, rows)
    if lacks:
        return "not known", lacks, None
    held, known = specs(root), gap.get("known", {})
    named = [s for s, (_, text) in held.items() if gap["proposal"]["row"] in text]
    same = [s for s, said in known.items() if said == "same"] or named
    for slug in same:
        if slug not in held:
            return "not known", [f"known: there is no spec {slug}"], None
        if not unbuilt(held[slug][0]):
            return (
                "not known",
                [f"{slug} is finished and has this: a plain defect, or say why it is not the same"],
                None,
            )
        return "engine change", [], slug
    lacks = [
        f"known: is it {held[s][0]}? Answer `same`, or why not"
        for s in nearest(gap, held)
        if not known.get(s)
    ]
    return ("not known", lacks, None) if lacks else ("engine change", [], None)


def moved(base, tries):
    """Which metrics a row moved by over 2 percent, with the range it reached."""
    out = []
    for key, was in base.items():
        got = [m[key] for m in tries if m.get(key) is not None]
        far = max((abs(v - was) for v in got), default=0) if was is not None else 0
        if far > 0.02 * abs(was or 0) and not key.startswith("crown_profile"):
            out.append(f"{key} {min(got):.3g} to {max(got):.3g} (was {was:.3g})")
    return "; ".join(out[:4]) or "the shape, no metric"


def table(gap, root):
    """One line a row: the values tried, what they moved, why that is not enough."""
    out = ["| Row | Tried | Moved | Why it does not reach the tree |", "|---|---|---|---|"]
    base = iteration(gap, root, gap["from"])[1]["mean"]
    for entry in gap["rows"]:
        found = [iteration(gap, root, n)[:2] for n in entry["tries"]]
        values = [
            f"{patch['set'][entry['row']]:.4g}" + ("" if metrics["status"] == "ok" else " (refused)")
            for patch, metrics in found
        ]
        what = moved(base, [metrics.get("mean", {}) for _, metrics in found])
        out.append(f"| `{entry['row']}` | {', '.join(values)} | {what} | {entry['why']} |")
    return "\n".join(out)


def line(gap, slug, today):
    return (
        f"- {today}, {gap['tree']}: {gap['fault']} Evidence: `.flow/evidence/{slug}/`, "
        f"tune session {gap['session']}."
    )


def spec(gap, slug, root, today):
    new = gap["proposal"]
    return f"""---
id: {slug}
title: {json.dumps(gap["title"])}
---

## Goal

{gap["missing"]}

Found by the tree check on {today}. Parameters cannot reach it; the tries are below.

## Acceptance Criteria

- **R1:** {gap["acceptance"]}
- **R2:** `{new["row"]}` ({new["unit"]}, {new["low"]:g} to {new["high"]:g}) acts by degree on every tree. {new["meaning"]} At 0 every shipped preset's tree is as before.
- **R3:** The tree of the evidence is drawn again beside a photograph, and the fault is gone.

## Boundaries

- No species or template branch, in the grower or the renderer.

## Decision Context

- Cause, not shape: {gap["cause"]}
- An organ that exists: {gap["organ"]}
- Different seeds: {gap["seeds"]}
{line(gap, slug, today)}

{table(gap, root)}

The try that comes nearest: `.flow/evidence/{slug}/try-{gap["picture"]}.jpg`.

## Open Questions

None.
"""


def picture(source, target):
    sp.run(["magick", source, "-quality", "85", target], check=True)


def file(gap, root=REPO):
    """Writes the finding on the branch at hand. Nothing is committed or published."""
    said, notes, slug = answer(gap, root)
    if said != "engine change":
        raise SystemExit(f"{said}, nothing filed:\n- " + "\n- ".join(notes))
    branch = sp.run(
        ["git", "-C", root, "branch", "--show-current"], capture_output=True, text=True
    ).stdout.strip()
    if branch in ("", "master"):
        raise SystemExit("on a branch only: a spec reaches master through the parent or a pull request")
    today = f"{datetime.date.today():%-d %b %Y}"
    if slug:
        path = specs(root)[slug][0]
        with open(f"{root}/{path}") as f:
            text = f.read()
        if f"tune session {gap['session']}." in text:
            return path
        new = line(gap, slug, today)
        head, found, rest = text.partition("## Decision Context\n\n")
        text = (
            head + found + new + "\n" + rest
            if found
            else text.rstrip() + f"\n\n## Decision Context\n\n{new}\n"
        )
    else:
        slug = re.sub(r"[^a-z0-9]+", "-", gap["title"].lower()).strip("-")[:57].rstrip("-")
        path = f"{SPECS}/open/{slug}.md"
        text = spec(gap, slug, root, today)
    evidence = f"{root}/.flow/evidence/{slug}"
    os.makedirs(evidence, exist_ok=True)
    with open(f"{evidence}/gap-{gap['session']}.json", "w") as f:
        json.dump(gap, f, indent=1)
    sheet = f"{session(gap, root)}/iter/{gap['picture']}/{view(gap)}"
    picture(sheet, f"{evidence}/try-{gap['picture']}.jpg")
    os.makedirs(f"{root}/{SPECS}/open", exist_ok=True)
    with open(f"{root}/{path}", "w") as f:
        f.write(text)
    return path


def main(step, path):
    gap = load(path)
    if step == "try":
        grow(gap)
        with open(path, "w") as f:
            json.dump(gap, f, indent=1)
    elif step == "check":
        said, notes, slug = answer(gap)
        print(said + (f", already in {slug}" if slug else ""), *notes, sep="\n- ")
    elif step == "file":
        print(file(gap))
    else:
        raise SystemExit(__doc__)


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit(__doc__)
    main(*sys.argv[1:])
