---
id: a-trunk-s-bark-never-folds-over-itself-at-a-bend
title: "A trunk's bark never folds over itself at a bend"
after: [bark-breaks-into-plates-and-flakes-never-into-level-bands]
---

# A trunk's bark never folds over itself at a bend

## Goal

A straight, level edge crosses the trunk of some trees, as if one piece of trunk stood in another. It was seen on 28 Dec 2026 on a fitted English oak and on a fitted London plane, in our renderer and in three.js, and it is on master.

It is one trunk, not two. The surface is drawn through rings round a middle line. A young shoot grew with small jogs a centimetre or two apart; the trunk that thickened round it is now 30 cm in radius and more. At a jog the rings tilt by a few degrees, and on the inside of the bend the next ring then lies behind the one before it: the bark folds back over itself. A real trunk buries such a jog under its later rings of wood.

After this, no trunk or thick limb shows such an edge.

## Acceptance Criteria

- **R1** A test measures, over many seeds, how far each ring of a trunk lies behind the one below it, at 64 points round the ring. It is red on master at the numbers below, and 2 mm is its bar on every shipped preset and on the made trees kept with it.
- **R2** The same holds for limbs thicker than 5 cm in radius, measured on 28 Dec 2026: western hemlock 18.5 mm in 42 places, English oak 16.5 mm in 2, London plane 4.1 mm in 3.
- **R3** The English oak, the London plane and the Scots pine are shown before and after with the bend filling the picture: no edge, and the bark runs through.
- **R4** The trunk keeps its lean and its larger bends. How far the middle line moves is measured and shown. Leaves, twigs and limbs stay joined to the wood that bears them.
- **R5** It is by degree: a thin stem keeps its jogs, and they fade as the wood thickens. No new row and no species branch.
- **R6** What it costs in growing and surfacing the twelve presets is measured. The steps, the CPU surface, the device surface and the Unreal and three.js trees show the same trunk.

## Boundaries

- Growth is not changed: only where the surface is drawn round it.
- Folds where a limb leaves the trunk are another matter.

## Decision Context

- Measured on master c61a2bcb0, 28 Dec 2026: trunk rings above the ground and over 5 cm in radius, twelve presets, seeds 1 to 30.

  | tree | seeds over 2 mm | over 5 mm | deepest fold |
  |---|---|---|---|
  | Scots pine | 22 of 30 | 16 | 21.7 mm, seed 1, 4.82 m up |
  | Laurelin | 3 | 3 | 21.2 mm, seed 25, 10.30 m up |
  | Telperion | 2 | 2 | 122.5 mm, seed 7, 13.18 m up |
  | European beech | 2 | 1 | 13.2 mm, seed 17, 6.80 m up |
  | Japanese maple | 2 | 1 | 5.4 mm, seed 5, 1.71 m up |
  | Norway spruce | 1 | 0 | 2.6 mm, seed 24, 2.79 m up |
  | the other six | 0 | 0 | 1.3 mm |

  Made trees, seed 1: western hemlock 36.1 mm in 19 places, English oak 15.3 mm in 8, black walnut 12.2 mm in 3, London plane 11.7 mm in 5, dawn redwood none. On the plane the deepest fold is 1.86 m up, where the edge is seen: rings 14 mm apart, radius 333 mm, a turn of 4 degrees.
- Cause, read in the code and checked by runs: `smooth_thick_centerline` (`pipeline/surface/stool.rs`) was written against exactly this fold, but it works only on trees with several stems from one foot or with water-storing wood. `relax` (`pipeline/surface/shoulders.rs`) spreads sharp bends too, and is called only where the tree stores water.
- Lifting the first restriction alone is not enough. The English oak has one stem from its foot, so the first step already ran on it, twice over, and left 15 mm. Run on every tree it still leaves 14.8 mm on the oak and moves the plane's middle line by 58 to 93 mm.
- The second step on every tree, repeated until nothing changes, leaves no fold over 2 mm on any trunk or limb measured but the date palm's leaf bases, which are a matter of their own. With the limit it already uses for limbs (0.78) for trunks too, the deepest fold left is 1.1 mm, the plane's middle line moves 8 mm and the pine's 25 mm, and birch does not move at all. Trial runs in a scratch copy, 28 Dec 2026; the choice is the host's.
- An earlier note on the bark's pull request said that two pieces of trunk meet there and one stands proud. That was a wrong reading of the picture.
- Host, 28 Dec 2026: the second step (`relax`) serves every tree and is repeated until nothing changes, with no cap on the rounds. The proof that it ends stands beside the code: each round with a move shortens the run by a fixed amount. The first step keeps its trees (several stems from one foot, stored water).
- Builder, 28 Dec 2026: a sharp bend is measured against the mean of the two pieces that meet in it, no longer the shorter one. A ring now lies between its pieces by their lengths (#487), so the mean is what folds. The shorter one moved trunks that did not fold by up to 171 mm.
- Host, 28 Dec 2026, on pictures: a trunk's limit is 0.2 and a limb's 0.78, on every tree. At 0.78 no ring of the oak's trunk lies behind another, yet its inner side is squeezed to a fifth and a level edge still shows; at 0.35 a line is left in the bark; at 0.2 the bark runs through. The trunks may move for it.
- Builder, 28 Dec 2026: the stub under the ground follows a leaning foot only as far as keeps the bark from folding (0.78). The Oregon oak's foot stays upright so, which its roots' test asks for.
- Builder, 28 Dec 2026: every limb now starts where its bearer is drawn. Limbs did not follow a trunk smoothed by the first step before, on trees with several stems; a Japanese maple's limb feet move up to 63 mm for it.
- The base changed while this was built. #487 weighs a ring's direction by its pieces' lengths, which alone ended most folds of the table above; what was left, and this change, are in the result.
- Builder, 28 Dec 2026, after the first review: a fold can stay where stout wood bends sharply at a piece that bears leaves, because leaves are packed along that straight piece and the wood may not move under them (R4). Such a place needs a bend of about 40 cm in one piece on wood over 5 cm in radius; there is none on the nine trees asked, two seeds each.
- Known limit, host, 28 Dec 2026: a trunk cut at a height ends in a ring that stands where the wood grew, while the whole tree was drawn there with its bends spread. So a stump can step sideways at the cut: from 185 to 443 mm on Telperion seed 7 (radius 765), 67 to 121 and 8 to 39 on the made oak's seeds 4 and 5, 1 to 24 on the Oregon oak's seed 3, 0.5 to 23 on Laurelin's and 1 to 15 on the Scots pine's. `a-cut-limb-keeps-its-width` draws the cut's end on the whole tree's line and takes these numbers as its bar.

## Result

[What was measured](../evidence/a-trunk-s-bark-never-folds-over-itself-at-a-bend/RESULT.md).
