---
id: a-pine-a-hair-from-itself-still-grows
title: "A pine a hair from itself still grows"
---

## Goal

Every point of the tree space grows a tree. Today a Scots pine moved by a millionth towards a broadleaf is sometimes refused, and so is the pine by itself when its needles live 2.9999999 years in place of 3. The owner wants every point to grow.

## Acceptance Criteria

- **R1:** The shipped Scots pine with `/traits/wood/leafYears` at 3 less 1e-7, 5e-7, 1e-6, 2e-6 and 4e-6 grows with seeds 1 to 12. Today seed 1 is refused at the first three and seed 9 at the first.
- **R2:** The Scots pine moved by 1e-8, 1e-7, 1e-6, 1e-5 and 1e-4 towards each other shipped species grows with seeds 1 to 12.
- **R3:** `[inferred]` On those trees no triangle of the wood collapses (`dropped` is 0), so the limit is not merely missed by less.
- **R4:** `[inferred]` No shipped preset's tree changes, or by nothing that can be seen, with pictures of the most changed (host, 27 Dec 2026).
- **R5:** A Norway spruce of six years' needles walks to a broadleaf past three years with 12 seeds, nothing collapsed (host, 27 Dec 2026).
- **R6:** Other rows that shrink a length to nothing in the same way are searched for and listed here, not mended (host, 27 Dec 2026).

## Boundaries

- The limit on collapsed triangles is not raised and not removed: it is right that it names a fault upstream.
- Two rings that stand too close are not joined in the surface: that would hide the next cause (host, 27 Dec 2026).

## Decision Context

**Built:** the end of a shoot of one internode stays straight until it turns over 0.1 mm of wood (`bud_bend`, `SLIVER_M`, the length under which a cut leaves no piece of twig either). At that point its end moves by 0.02 mm and its leafy wood gets 0.1 mm shorter: that is the size of the step.

**Tried first: let the angle grow with `crookedness` and keep the room whole** (host). The bend itself comes out right, and its end moves as far as before to first order. But a shoot's leaves sit on the straight wood before its bend, and with the whole room taken that is 40 % of the shoot from the first crook on, where a straight shoot bears along all of it. At 2.999 years the pine of seed 2 kept 4,311 of its 22,655 bundles of needles. Letting the bend bear its share as well gave 4,326: the bundles need one straight run. A third ring on a straight pine shoot would also have cost 13 % more triangles.

**Where it was refused:** wherever the wood is built as a mesh on the processor, so the package's mesh and the exported file. The renderer draws the wood from its curve and showed the pine at 2.9999999 before the repair too.

**Results,** in place of the figures below:

| | Before | After |
|---|---|---|
| Pine, 12 seeds, five values just under 3 years (R1) | refused on seeds 1 and 9 | 60 of 60 grow, nothing collapsed |
| Pine towards 11 species, five shares, 12 seeds (R2) | refused at times | 660 of 660 grow, nothing collapsed |
| Spruce past three years to four broadleaves, 12 seeds (R5) | refused on seeds 3, 7 and 12, triangles lost on all | 12 of 12 grow, nothing collapsed |

**Shipped trees (R4):** eleven of twelve are the same byte for byte, on their own seed and seeds 1 to 6. The Japanese maple loses a ring on 2 to 8 shoots a tree, moves by 0.014 mm at most, and no leaf moves. In a picture of the whole tree at 1200 by 1200, 514 pixels differ slightly; close up none do.

**Other rows that do the same (R6), not mended.** Every real row but the materials was set 1e-6 beside its shipped value, both ends of its range, and 0, 0.5 and 1 to 6, on nine species at 14 years, one seed. What stood out was run again at the species' own age:

| Row | Where | What happens |
|---|---|---|
| `/canopy/leafletFanSpread` | date palm, 0.99999 to 0.9999999 | refused on 3 of 3 seeds, up to 556,718 triangles |
| `/canopy/skirtLength` | date palm, 1e-7 to 1e-5 | refused on 3 of 3 |
| `/canopy/leafBaseWidth` | date palm, 1e-7 and 1e-6 | refused on 3 of 3 |
| `/traits/form/oppositeBranching` | European beech at 0.999999 | refused on 3 of 3; at 0.9999999 it loses 18 to 66 triangles |
| `/traits/form/oppositeBranching` | Yoshino cherry and Japanese maple, just under 1 | grows, loses 4 to 36 triangles |
| `/canopy/rachisLength` | date palm, 1e-7 to 1e-3 | grows, with some 14,400 pieces under 0.02 mm |
| `/traits/form/caulineFrac` | Norway spruce, just over 0 | grows, 5 such pieces |

The search meets a row only at those values. A limit inside a rule, as three years was, stays unseen unless it falls on one of them, and rows a species leaves unset were not tried.

What follows is the finding before the repair.

All run on 61eb5ea9b, 27 Dec 2026, on a Mac with an M3 Max.

**The message:** `invalid input: surface triangles collapsed in float32 = 92`. The limit is four times the trunk's sides, 80 for the pine.

**Which trees:** a millionth of the way from the pine, seeds 1 to 12 and 42, eleven targets, 143 blends. Three are refused:

| Seed | Towards | Collapsed |
|---|---|---|
| 9 | silver birch | 92 |
| 9 | ordinary | 90 |
| 12 | Yoshino cherry | 84 |

All the others towards a tree that sheds its leaves pass by luck: they lose 54 to 58 triangles on average. Towards the Norway spruce and the date palm none collapses. On branch `a-young-tree-grows-on-after-its-first-year` 6 of 130 were refused and 1 of 130 on its base, with the same average, so the seedling did not make it worse.

**How near:** seed 9 towards the silver birch, collapsed triangles by the share of the way:

| 1e-9 | 1e-8 | 1e-7 | 1e-6 | 1e-5 | 1e-4 | 1e-3 | 1e-2 |
|---|---|---|---|---|---|---|---|
| 0 | 48 | 82, refused | 92, refused | 48 | 2 | 0 | 0 |

**One row does it.** Of all rows that move, only `/traits/wood/leafYears`, from 3 to 2.999998, collapses anything when moved alone. No blend is needed: the shipped pine is refused at 2.9999999 with seed 1 (90) and seed 9 (90).

**What collapses:** thin shoots with three rings of 4 to 9 sides, some 46 on seed 9. Two of the rings stand so close that one side of both falls on the same 32-bit number, and the two triangles between have no area.

**Why:** `leaf_persistence` (`twig_steer.rs`) reaches 1 at three years, and `crookedness` is what is left of it. `twigs.rs:908` turns the end of a shoot of one internode as soon as `crookedness` is over 0, in a room that shrinks with it. At 2.9999999 years that room is far under a micrometre long, and a 32-bit number at 9 m holds steps of about one micrometre. Checked in a scratch copy: with `crookedness` alone held at 0 there, seed 1 grows and nothing collapses; holding any of the eleven other readers of `leaf_persistence` instead still ends in the refusal. The side twigs that shrink with leaf age (`fade`) were suspected first and are not it.

**Which other trees:** any point whose needles live just under three years, so also the spot on a walk from a six-year spruce to a broadleaf where it passes three. Not measured there.

**Flowers at the step:** a flower at a shoot's tip is drawn from the tip's own key and points along its last piece of wood. Both are others for a shoot with one node than for one with two, so where a shoot crosses the 0.1 mm its tip flower may come, go or turn. Before, the same happened where the crook left 0. The shipped cherry's file is the same byte for byte.

**Checked again** on Linux, 27 Dec 2026, on f722387f7: the 660 trees of R2 all grow with nothing collapsed, and without the repair both tests of `every_point_grows.rs` keep 0 of 12 trees. R2 has no test of its own: the row that did it is tested directly.

## Open Questions

None. The host settled how the bend comes in on 27 Dec 2026.
