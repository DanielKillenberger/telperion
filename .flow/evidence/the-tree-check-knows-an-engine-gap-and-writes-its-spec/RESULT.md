# Result, 23 Dec 2026

Two real findings went through `scripts/tree-check/gap.py`. No judge was run and no verdict on a species is part of this.

## A defect that looks like an engine gap

Silver birch preset, 20 years, seed 1 (`defect.json`). `/canopy/upward` at -1, -0.5, 0.5 and 1 gives the tree of the start, digest `a3180886c56006e3`, five times. The answer is `defect`: a stage is said to read the row and it changes nothing.

`/canopy/cauline` gives another tree at 0 (`7b8c5aab9c912b52`) and the same one at 0.25, 0.75 and 1. The check says that two values give one tree and asks for a reason.

Both are the rows of the open spec `a-grown-tree-s-leaves-sit-the-way-its-species-says`. The text this check had before today asked for a try at the extreme and a plausible missing cause. It had both here, so it could have called this an engine gap. It had no measure of "nothing moved": leaf direction moves none of the metrics.

## A gap no spec has

A flower cluster whose stalks fork, as in rowan (`gap.json`, `gap.jpg`). Cherry preset, 15 years, seed 1, with rowan-sized flowers. Seven rows were tried at four values each. All 28 change the tree and none lets a stalk bear stalks: 64 flowers stand on bare stalks like a shaving brush. A rowan's head is made of small groups on forking stalks ([photograph](https://commons.wikimedia.org/wiki/File:Sorbus_aucuparia_inflorescence_kz.jpg), Kenraiz, CC BY-SA 4.0).

- The check first named five specs to be answered, then said `engine change` and wrote `drafted-spec.md`. It is kept here as a draft and not in `.flow/specs/open/`: whether to queue it is the host's decision.
- A second report with the same proposed row was answered "already in" that spec.
- The fault was named by the session that built the check, not by a judge.

## A run

One silver birch went from `trees.json` through `draw.py` (2 minutes, most of it waiting for the card), `card.mjs` and `check.py first`; the pictures, the pair sheet and the prompt were looked at. Judges' answers are tested only with lines written by hand.

## Cost

The 28 tries of the flower cluster took 4 minutes 30 seconds inside the queue, the 8 of the birch 72 seconds, nearly all of it `tune` growing the tree and drawing the sheets at both ends.
