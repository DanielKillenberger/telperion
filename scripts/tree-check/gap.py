"""Decides whether a fault needs an engine change, and files the spec for it.

  python3 -I gap.py try   <gap.json>   grows each listed row at both ends and at two values between
  python3 -I gap.py check <gap.json>   the answer, and what is missing for a firmer one
  python3 -I gap.py file  <gap.json>   writes the spec, or a line in the spec that has the gap already

The answers: `engine change`; `defect`, a parameter that should act and does not, an
ordinary bug report; `not known`, which files nothing. sorting.md has the rules and the
fields of gap.json. `try` grows and draws through `tune`.
"""

import datetime
import json
import math
import os
import re
import subprocess as sp
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from tries import REPO, catalogue, grow, iteration, load, session, tried, view

SPECS = ".flow/specs"
WRITTEN = ("title", "tree", "fault", "missing", "cause", "organ", "seeds", "acceptance")
FAULT = re.compile(r"[A-Z]:(fatal|major):\S")
# As the form on GitHub names them (.github/ISSUE_TEMPLATE/1-tree.yml).
NO_SETTING, TOO_EARLY = "No setting for it", "A setting stops too early"
NEAREST = 5  # specs that have to be answered by name before a new one is written


def proposal(gap, rows):
    """What the proposed parameter lacks. One that exists may be asked to reach further."""
    new = gap.get("proposal") or {}
    lacks = [f"proposal: {k} is missing" for k in ("row", "meaning", "unit") if not new.get(k)]
    if lacks:
        return lacks
    low, high = new.get("low"), new.get("high")
    ranged = {type(low), type(high)} <= {int, float}  # true is no number
    if new["row"] in rows:
        least, most = (rows[new["row"]] or {}).get("bounds", (-math.inf, math.inf))
        if not (ranged and low <= least and most <= high and (low < least or most < high)):
            lacks.append(
                f"proposal: {new['row']} exists; give a range that holds its own and reaches further, or a new row"
            )
    elif not re.fullmatch(r"/[a-z]\w*(/\w+)+", new["row"]):
        lacks.append(f"proposal: {new['row']} is not a new row")
    if new["row"] not in rows and not (ranged and low <= 0 < high):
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
    if not FAULT.match(gap.get("fault", "")):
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
        if not row:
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
    if not pictured(gap, root, gap.get("picture")):
        lacks.append(f"picture: the iteration that comes nearest, with its {view(gap)}")
    lacks += pull(gap, root)
    lacks += proposal(gap, rows)
    proposed = (gap.get("proposal") or {}).get("row")
    if proposed in rows and proposed not in [entry["row"] for entry in gap.get("rows", [])]:
        lacks.append(f"rows: {proposed} is to reach further, so it has to be tried too")
    if lacks:
        return "not known", lacks, None
    return destination(gap, specs(root), proposed in rows)


def pictured(gap, root, n):
    found = iteration(gap, root, n)
    return bool(found) and os.path.exists(f"{found[2]}/{view(gap)}")


def pull(gap, root):
    """What is missing where two needs pull against each other: `against` holds the fault that
    gets worse as the first is mended, and the try that mends it instead."""
    other = gap.get("against")
    if not other:
        return []
    out = [] if FAULT.match(other.get("fault", "")) else ["against: the other fault, as `K:major:...`"]
    if str(other.get("picture")) == str(gap.get("picture")) or not pictured(gap, root, other.get("picture")):
        out.append(f"against: another iteration, which mends the other fault, with its {view(gap)}")
    return out


def destination(gap, held, exists):
    """The answer once the proof is whole: the spec that has the gap, a new one, or
    the specs that still have to be answered by name. A finished spec that names a row
    which `exists` built it and says nothing on how far it should reach, so it is not asked about."""
    known, row = gap.get("known", {}), gap["proposal"]["row"]
    lacks = [f"known: there is no spec {slug}" for slug in known if slug not in held]
    has_row = [s for s, (_, text) in held.items() if re.search(re.escape(row) + r"(?![\w/])", text)]
    built = [s for s in has_row if exists and not unbuilt(held[s][0])]
    near = nearest(gap, {s: spec for s, spec in held.items() if s not in built})
    asked = dict.fromkeys([s for s in has_row if s not in built] + near)
    lacks += [f"known: is it {held[s][0]}? Answer `same`, or why not" for s in asked if not known.get(s)]
    same = [slug for slug, said in known.items() if said == "same"]
    if len(same) > 1:
        lacks.append(f"known: `same` can stand at one spec only, not at {', '.join(same)}")
    lacks += [
        f"{slug} is finished and has this: a plain defect, or say why it is not the same"
        for slug in same
        if slug in held and not unbuilt(held[slug][0])
    ]
    if not same and not lacks and new_slug(gap) in held:
        lacks.append(f"title: {held[new_slug(gap)][0]} has this name already; choose another")
    return ("not known", lacks, None) if lacks else ("engine change", [], same[0] if same else None)


def new_slug(gap):
    return re.sub(r"[^a-z0-9]+", "-", gap["title"].lower()).strip("-")[:57].rstrip("-")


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


def still(gap, n):
    return f"try-{gap['session']}-{n}.jpg"


def shown(gap):
    """The iterations whose pictures are kept as proof."""
    return [gap["picture"], *([gap["against"]["picture"]] if gap.get("against") else [])]


def stops(gap, root):
    """What stops the tree, in the form's words, and how far a row that exists has to reach."""
    new = gap["proposal"]
    if new["row"] not in catalogue(root):
        return NO_SETTING
    return f"{TOO_EARLY} (`{new['row']}`, needed {new['low']:g} to {new['high']:g})"


def line(gap, slug, root, today):
    at = [f"`.flow/evidence/{slug}/{still(gap, n)}`" for n in shown(gap)]
    if gap.get("against"):
        what = (
            f"{gap['fault']} Mending it ({at[0]}) makes another fault worse, "
            f"{gap['against']['fault']} Mending that ({at[1]}) brings the first back"
        )
    else:
        what = f"{gap['fault']} The try that comes nearest: {at[0]}"
    return f"- {today}, {gap['tree']}: {stops(gap, root)}. {what}, tune session {gap['session']}."


def spec(gap, slug, root, today):
    new = gap["proposal"]
    exists = new["row"] in catalogue(root)
    acts = "reaches this far, by degree," if exists else "acts by degree"
    today_as_before = "Every" if exists else "At 0 every"
    return f"""---
id: {slug}
title: {json.dumps(gap["title"])}
---

## Goal

{gap["missing"]}

**What stops it?** {stops(gap, root)}.

Found by the tree check on {today}. Parameters cannot reach it; the tries are below.

## Acceptance Criteria

- **R1:** {gap["acceptance"]}
- **R2:** `{new["row"]}` ({new["unit"]}, {new["low"]:g} to {new["high"]:g}) {acts} on every tree. {new["meaning"]} {today_as_before} shipped preset's tree is as before.
- **R3:** The tree of the evidence is drawn again beside a photograph, and the fault is gone.

## Boundaries

- No species or template branch, in the grower or the renderer.

## Decision Context

- Cause, not shape: {gap["cause"]}
- An organ that exists: {gap["organ"]}
- Different seeds: {gap["seeds"]}
{line(gap, slug, root, today)}

{table(gap, root)}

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
        new = line(gap, slug, root, today)
        head, found, rest = text.partition("## Decision Context\n\n")
        text = (
            head + found + new + "\n" + rest
            if found
            else text.rstrip() + f"\n\n## Decision Context\n\n{new}\n"
        )
    else:
        slug = new_slug(gap)
        path = f"{SPECS}/open/{slug}.md"
        text = spec(gap, slug, root, today)
    evidence = f"{root}/.flow/evidence/{slug}"
    os.makedirs(evidence, exist_ok=True)
    with open(f"{evidence}/gap-{gap['session']}.json", "w") as f:
        json.dump(gap, f, indent=1)
    for n in shown(gap):
        picture(f"{session(gap, root)}/iter/{n}/{view(gap)}", f"{evidence}/{still(gap, n)}")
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
