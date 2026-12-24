"""The list of severe faults of a species and the ending of each. No model is asked.

<run>/faults.json has one entry a species: {"item", "scientific", "common", "judged",
"faults", "notes"}. A fault is {"id", "round", "by", "letter", "severity", "text",
"ending"}. Whoever sorts (sorting.md) fills in the ending and what it asks for:

  mended        rows: {"/a/row": [from, to]}; for letter P, `card`: what the new card shows
  engine gap    spec: the name of the open or parked spec that has it
  defect        report: where the bug is reported
  not a fault   photograph: its file; shows: what in it contradicts the judge
  none          the fault is open; `next` may name the try that would settle it

A fault another judge or round has named already takes `same_as`, the id of the first, in
place of an ending. When a later round names a mended fault, it is open again until that
later entry, beside its `same_as`, gets an ending of its own. A fault may also carry a `target` and its `measured` value; nothing reads
them yet.
"""

import os

SEVERE = ("fatal", "major")
CLAIM = (
    "\"At reach\" means that no move that was tried brings the tree closer to the photographs. "
    "It does not mean that no such move exists, and it does not mean that the tree is good enough: "
    "only the owner publishes."
)


def severe(by, letter, severity):
    """What needs an ending: a severe fault, an answer nobody can read, and a tree the
    measuring tool refuses. Everything else is a note."""
    return severity in SEVERE or letter == "?" or (by, letter) == ("measured", "V")


def collect(tree, said, earlier=None):
    """One species' entry from (who, letter, severity, text) of everybody who found
    something, none where a judge is missing, after the faults of its earlier round."""
    entry = {k: tree[k] for k in ("item", "scientific", "common")} | {"judged": said is not None}
    kept = list(earlier["faults"]) if earlier else []
    number = max((f["round"] for f in kept), default=0) + 1
    first = max((f["id"] for f in kept), default=0) + 1
    new = [f for f in said or [] if severe(*f[:3])]
    faults = [
        {"id": n, "round": number, "by": by, "letter": c, "severity": s, "text": text, "ending": None}
        for n, (by, c, s, text) in enumerate(new, first)
    ]
    notes = list(earlier["notes"]) if earlier else []
    notes += [f"{by}: {c}:{s}:{text}" for by, c, s, text in said or [] if not severe(by, c, s)]
    return entry | {"faults": kept + faults, "notes": notes}


def lacks(fault, held, run):
    """What an ending still needs before it counts. `held` are the specs by name."""
    ending = fault.get("ending")
    if ending == "mended":
        if fault["letter"] == "P" and fault.get("card"):
            return []
        rows = fault.get("rows") or {}
        moved = all(isinstance(v, list) and len(v) == 2 and v[0] != v[1] for v in rows.values())
        return [] if rows and moved else ["rows: which moved, as {row: [from, to]}"]
    if ending == "engine gap":
        spec = fault.get("spec")
        if spec not in held:
            return [f"spec: there is no spec {spec}"]
        if "/open/" not in held[spec][0] and "/parked/" not in held[spec][0]:
            return [f"spec: {spec} is finished; the fault is a defect, or needs another try"]
        return []
    if ending == "defect":
        return [] if fault.get("report") else ["report: where the bug is reported"]
    if ending == "not a fault":
        there = fault.get("photograph") and os.path.isfile(os.path.join(run, fault["photograph"]))
        out = [] if there else ["photograph: the file that contradicts the judge"]
        return out if fault.get("shows") else [*out, "shows: what the photograph shows instead"]
    return [f"ending: {ending} is none of the four"]


def settled(entry, held, run):
    """The species' faults, each counted once: [(fault, all who named it, why it is open or none)].
    The ending is that of the last round that gave one."""
    faults = {f["id"]: f for f in entry["faults"]}
    first = {i: f for i, f in faults.items() if f.get("same_as") not in faults or f["same_as"] >= i}
    out = []
    for i, fault in first.items():
        named = [fault, *(f for f in faults.values() if f["id"] not in first and root(f, faults) == i)]
        ended = [f for f in named if f.get("ending")]
        last = max(ended, key=lambda f: f["round"], default=fault)
        if fault.get("same_as") is not None:
            why = f"same_as: no earlier fault {fault['same_as']}"
        elif not ended:
            why = next((f["next"] for f in reversed(named) if f.get("next")), "nobody has settled it")
        elif last["ending"] == "mended" and max(f["round"] for f in named) > last["round"]:
            why = "a later round names it again"
        else:
            why = "; ".join(lacks(last, held, run)) or None
        out.append((last, named, why))
    return out


def root(fault, faults):
    """The first fault a chain of `same_as` leads to. Ids only fall, so it ends."""
    while fault.get("same_as") in faults and fault["same_as"] < fault["id"]:
        fault = faults[fault["same_as"]]
    return fault["id"]


def worst(named):
    return next((s for s in SEVERE if any(f["severity"] == s for f in named)), "unsure")


def told(fault, named, why):
    """One line of the result."""
    line = f"{fault['letter']}, {worst(named)}: {fault['text']}"
    if why:
        return f"**open** {line} ({why})"
    how = {
        "mended": lambda: "; ".join(f"`{r}` {a} to {b}" for r, (a, b) in (fault.get("rows") or {}).items())
        or f"new card: {fault.get('card')}",
        "engine gap": lambda: f"`{fault['spec']}`",
        "defect": lambda: fault["report"],
        "not a fault": lambda: f"{fault['photograph']} shows {fault['shows']}",
    }[fault["ending"]]()
    other = " Without it the tree reads as another plant." if misleads(named) and fault["ending"] == "engine gap" else ""
    return f"{fault['ending']} {line} ({how}).{other}"


def misleads(named):
    """Whether it reads as another plant: letter I is the judges' word for that."""
    return any(f["letter"] == "I" for f in named)


def word(entry, held, run):
    if not entry["judged"]:
        return "not judged"
    return "not finished" if any(why for *_, why in settled(entry, held, run)) else "at reach"


def result(entries, held, run):
    """RESULT.md and the word for each species."""
    words = {e["item"]: word(e, held, run) for e in entries}
    out = [CLAIM]
    for each in ("at reach", "not finished", "not judged"):
        got = [e for e in entries if words[e["item"]] == each]
        out += ["", f"## {each}: {len(got)}"]
        for e in got:
            out += ["", f"### {e['item']} {e['common']} (*{e['scientific']}*)", ""]
            out += [f"- {told(*f)}" for f in settled(e, held, run)] or ["- no severe fault"]
            out += [f"- note, {n}" for n in e["notes"]]
    return "\n".join(out) + "\n", words


def gaps(runs, held, today):
    """One page over all species: each gap once, with its spec and the species that show
    it, most species first. `runs` are (folder, entries); a species' last run counts."""
    last = {e["scientific"]: (e, run) for run, entries in runs for e in entries if e["judged"] or e["faults"]}
    found = {}
    for name, (entry, run) in last.items():
        for fault, named, _ in settled(entry, held, run):
            if fault.get("ending") == "engine gap" and fault.get("spec") in held:
                found.setdefault(fault["spec"], {}).setdefault(name, (entry["common"], []))[1].extend(named)
    out = ["# What the engine cannot reach yet", ""]
    out += [f"Written by `check.py gaps` on {today} from the runs of {len(last)} species. Not kept by hand."]
    for slug, species in sorted(found.items(), key=lambda g: (-len(g[1]), g[0])):
        path, text = held[slug]
        title = next((x[7:].strip().strip('"') for x in text.splitlines() if x.startswith("title: ")), slug)
        state = "" if "/open/" in path or "/parked/" in path else " Finished since: judge these species again."
        out += ["", f"## {title}: {len(species)}", "", f"`{path}`.{state}", ""]
        for common, named in species.values():
            other = " Reads as another plant without it." if misleads(named) else ""
            out.append(f"- {common}, {worst(named)}: {named[0]['text']}.{other}")
    return "\n".join(out) + "\n"
