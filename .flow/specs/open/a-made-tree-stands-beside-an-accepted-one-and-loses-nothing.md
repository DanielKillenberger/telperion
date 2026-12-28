---
id: a-made-tree-stands-beside-an-accepted-one-and-loses-nothing
title: A made tree stands beside an accepted one and loses nothing
after: [an-agent-makes-a-tree-of-a-named-species-in-one-to-five, bark-breaks-into-plates-and-flakes-never-into-level-bands]
---

## Goal

A tree made by the tree maker is as convincing beside its photographs as one the owner accepted. The tool shipped without that, with a sorting step in its place.

It begins once the bark spec named above and the growth rules for clear trunks (branch `neighbours-clear-a-trunk-not-a-height`), for limbs that bend under their weight and for bare limbs that are shed have landed, and the starts are learned again (`bash scripts/tree-maker.sh --learn`).

## What is known

- On 27 Dec 2026 three species were made from nothing and a blind judge took the accepted tree each time: rubber tree (bare twigs, short leaflets, tiers), windmill palm (straps for fans), thorn acacia (leaves read as simple, no umbrella). The palm had no start with fans, since the accepted one was withheld; the acacia's leaves were the maker's fault and are mended.
- Of ten other species one had no severe fault and two only such as no parameter mends.
- 12 of 30 trees made have a bristling edge and 14 a crown too open or in tiers. The rules of growth are being mended for two causes, so look again before anybody searches further (host, 27 Dec 2026).
- 16 of 30 trees lack fruit or cones their sheet names. Mostly the maker did not try them.
- Both of a pair stood at the sheet's age; the acacia had been accepted at 115 years and the palm at 17.

Trials and counts: `.flow/evidence/an-agent-makes-a-tree-of-a-named-species-in-one-to-five/` (`JUDGE.md`, `RESULT.md`).

## Acceptance Criteria

- **R1** Three species the owner has accepted are made from nothing, at the age they were accepted at. A judge that does not know which is which finds the new tree no worse than the accepted one in at least two of three, and no new tree has a severe fault. A start of the same build stays among the starts where the accepted tree is the only one of it.
- **R2** For ten species not made while the tool was changed, a separate judge finds no severe fault that a parameter could mend.
- **R3** Where a sheet names fruit or cones for the season shown and the tree bears none, the maker's reply says so, and the belief is not `ready`. Built on 28 Dec 2026 by `the-tree-maker-is-ready-for-a-series`; what is left here is to see it hold on the trees of R1 and R2.
- **R4** The belief is held against those thirteen trees: none that the judge faults severely is `ready`.

## Boundaries

- Time and tokens stay as they are: median at most 3 minutes and 40,000 new tokens, none over 5 minutes.
- No engine work here; what the engine cannot do is named and goes into its own spec.

## Decision Context

- Host, 27 Dec 2026: the tool ships with its sorting; likeness against accepted trees is judged again once bark and growth rules have landed.

## Open Questions

None.
