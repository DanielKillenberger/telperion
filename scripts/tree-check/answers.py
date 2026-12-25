"""Reads the judges' answers. No model is asked."""

import glob
import json
import re

LETTERS = set("HSLZCFBAIVPTKWXRDN")  # the letters of rubric.md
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


def read(run, step):
    """item -> its findings. None for an item without a readable line, or whose judge
    missed more than one picture's mark: that judge has not seen it."""
    with open(f"{run}/{step}.json") as f:
        held = json.load(f)
    out = {h["item"]: None for h in held.values()}
    for path in sorted(glob.glob(f"{run}/answers/{step}.*.txt")):
        with open(path) as f:
            lines = f.readlines()
        for line in lines:
            cells = [c.strip().strip("`*") for c in line.strip().strip("|").split("|")]
            if len(cells) < 3 or cells[0] not in held:
                continue
            h = held[cells[0]]
            seen = sum(x == y for x, y in zip(re.findall(r"[A-Z][2-9]", cells[1]), h["marks"]))
            if seen >= len(h["marks"]) - 1:
                out[h["item"]] = findings("|".join(cells[2:]))
    return out
