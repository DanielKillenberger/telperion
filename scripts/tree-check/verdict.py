"""Reads judges' answers and applies the plain rules. No model is asked."""

import glob
import json
import re

SEVERE = {"fatal", "major"}
LETTERS = set("HSLZCFBAIVPTKWXRDN")  # the letters of rubric.md
SHARED = {"T", "K", "W"}  # trunk, forking, a part in the wrong place: one fault when both judges name it
NOTHING = re.compile(r"(none|no faults?|nothing|n/?a|-+|\u2013|\u2014)?\W*$", re.I)
FINDING = re.compile(r"([A-Z])\s*:\s*(fatal|major|minor|unsure|later)\s*:\s*(.*)", re.I | re.S)


def findings(text):
    """(letter, severity, text) of every finding. What cannot be read is kept
    as ("?", "unsure", text), so a person is asked."""
    out = []
    for part in re.split(r"\s;\s|;(?=\s*[A-Z]:)", text.strip()):
        part = part.strip().strip("`*|").strip()
        m = FINDING.match(part)
        if m and m[1].upper() in LETTERS:
            letter, severity = m[1].upper(), m[2].lower()
            # `later` belongs to X and X to `later`; another pairing is a slip a person settles.
            fits = (letter == "X") == (severity == "later")
            out.append((letter, severity if fits else "unsure", m[3].strip()))
        elif re.match(r"\S{1,12}\s*:", part) or (part and not out and not NOTHING.match(part)):
            out.append(("?", "unsure", part))
        elif part and out and not NOTHING.match(part):  # a semicolon inside a finding's own text
            out[-1] = out[-1][:2] + (out[-1][2] + "; " + part,)
    return out


def coded(found, own="PASS"):
    """The plain rule over one judge's findings and that judge's own verdict."""
    severe = {letter for letter, s, _ in found if s in SEVERE}
    if severe == {"P"}:
        return "CARD"
    if severe or own == "REFUSE":
        return "REFUSE"
    return "DOUBT" if own == "DOUBT" or any(s == "unsure" for _, s, _ in found) else "PASS"


def together(first, second):
    """A trunk, forking or flower-place fault both judges name is major if either
    calls it so. Same letter counts as same fault; code cannot compare the words."""
    shared = {c for c, *_ in first} & {c for c, *_ in second} & SHARED
    raised = {c for c, s, _ in first + second if c in shared and s in SEVERE}

    def lift(found):
        return [(c, "major" if c in raised and s not in SEVERE else s, t) for c, s, t in found]

    return lift(first), lift(second)


def outcome(first, second=None, refused=False):
    """What happens to a tree, from {"findings", "verdict"} of the first judge and,
    once that judge or the numbers (`refused`) refuse it, of the second."""
    a = coded(first["findings"], first["verdict"])
    if a != "REFUSE" and not refused:
        return a
    if second is None:
        return "SECOND"  # not settled: the second judge has to look
    b = coded(together(first["findings"], second["findings"])[1], second["verdict"])
    return "REFUSE" if b == "REFUSE" else "DOUBT"


def read(run, step):
    """item -> {verdict, findings}. An item without a readable line, or whose
    judge missed more than one picture's mark, is `unread`: a person is asked."""
    with open(f"{run}/{step}.json") as f:
        held = json.load(f)
    out = {h["item"]: {"verdict": "DOUBT", "findings": [], "unread": True} for h in held.values()}
    for path in sorted(glob.glob(f"{run}/answers/{step}.*.txt")):
        with open(path) as f:
            lines = f.readlines()
        for line in lines:
            cells = [c.strip().strip("`*") for c in line.strip().strip("|").split("|")]
            if len(cells) < 4 or cells[0] not in held:
                continue
            h = held[cells[0]]
            seen = sum(x == y for x, y in zip(re.findall(r"[A-Z][2-9]", cells[1]), h["marks"]))
            own = re.search(r"PASS|REFUSE|DOUBT", cells[2].upper())
            if seen >= len(h["marks"]) - 1:
                out[h["item"]] = {
                    "verdict": own[0] if own else "DOUBT",
                    "findings": findings("|".join(cells[3:])),
                }
    return out
