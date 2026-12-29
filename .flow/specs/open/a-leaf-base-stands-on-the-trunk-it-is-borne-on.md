---
id: a-leaf-base-stands-on-the-trunk-it-is-borne-on
title: A leaf base stands on the trunk it is borne on
---

## Goal

A palm whose trunk turns back on itself is drawn with planks metres long standing out of it. The host, 29 Dec 2026: "The plank is a wood fault and not acceptable anywhere in the space." After this, every leaf base ends on the bark beside the node that bore it, however the trunk runs.

## What is known

Measured on 29 Dec 2026 on master, by the test of R1 and a probe that ran it over more seeds and bends.

**Cause.** `swing` in `crates/telperion-core/src/pipeline/branching/leaf_bases.rs` asks how far the stem stands out past its girth under a base, so that the base can be pushed clear of a trunk that turns at every node. It asks every segment of the whole stem and keeps each one that lies level with the base along the base's axis. On an upright trunk only the stretch at the base is level with it. On a trunk that turns back on itself, a stretch metres away is level with it too, and `Section::clear` pushes the base's bark and end out by that distance.

**Smallest recipe.** The shipped date palm at seed 44117 with two rows moved: `tropism` 0 and `wander_rad_per_m` 0.85. 105 of its 256 bases ended off their trunk, by up to 4.43 m.

**Where it shows.** No shipped tree: the date palm and the maker's windmill palm push no base past 0.04 girths at 24 seeds each. 0.6.2 cannot show it, because `swing` came with #473 on 28 Dec 2026. Master can, for a visitor who moves both rows far; the website's own opening sheet did, with o06 at its old seed.

## The cure

A base stands on the smoothed centreline, the mean of the trunk over two girths either way of its depth, less near the crown and the foot. The push makes up for what that mean smooths away, so only the stretch the mean is taken over, and the base's own height, can stand out from it. `swing` asks exactly that stretch, and one function (`averaged`) says how long it is for both. It is no clamp on the push and no new row.

So a base ends at most its own length, the bark's girth, two girths and its own height from its centreline, whatever the bend. That bound is the test's line.

Seeds with a base past that line and the farthest of them, the shipped date palm at 48 seeds each (1 to 24 and 44117 to 44140):

| Trunk | Before | After |
| --- | --- | --- |
| tropism 0, wander 0.85 | 11, 9.5 m | 0 |
| tropism 0, wander 1.2 | 27, 10.9 m | 0 |
| tropism 0, wander 1.6 | 36, 9.6 m | 0 |
| tropism 0, wander 2.0 | 40, 9.3 m | 0 |
| tropism 0, wander 3.0 | 32, 6.9 m | 0 |
| o06's trunk rows on the date palm | 12, 9.5 m | 0 |

The largest push fell from 39 girths to 1.9. In a hairpin a base can still stand out by that much, some 0.6 m: there the trunk itself stands that far from the mean the base is set on.

A first cure walked from the bearing node as far as the trunk stays level with the base. It failed in hairpins narrower than the smoothing, by up to 7 m, and is not built.

**The shipped palms**, 24 seeds each, nodes and sections compared by a hash of every value: the windmill palm is byte-identical. On the date palm 25 of 6,144 bases move, the topmost and the lowest alone, by up to 0.013 mm: their stretch is shorter, and it is cut where it ends within a segment.

## Acceptance Criteria

- **R1** `a_base_stands_on_the_stretch_of_trunk_it_is_borne_on` (`crates/telperion-core/src/suite/leaf_bases.rs`) is green: the shipped date palm at wander 0.85 and 1.2 and with o06's trunk rows, 24 seeds each. Red before: "wander 0.85, seed 44117: 105 of 256 bases end off their trunk, by up to 4.43 m".
- **R2** The date palm and the windmill palm as shipped keep every base within 0.02 mm, at 24 seeds each.
- **R3** The tests of #473 stay green as they are: no base sinks into the trunk that turns under it.
- **R4** The palm of the smallest recipe is drawn before and after from two sides, and somebody who did not build the cure looks at both.

## Boundaries

- No change to how the trunk wanders or bends. A palm that lies on the ground is an ugly tree, not a broken one.
- No clamp on the push and no cap on wander: either would hide the cause.

## Decision Context

- The host asked for the cause, the spec and a red test, then approved the cure and its bound, with the smoothing's own constant and no second number (29 Dec 2026).
- The first review found that the push asked a fixed two girths while the centreline's mean narrows near the crown and the foot. The host chose one shared length for both and a cut at its ends, and accepted the 0.013 mm on the date palm: "a bound that holds by construction is worth it" (29 Dec 2026).
- The test's line was a base's length, the bark and two girths. It now adds the base's own height, because `swing` asks that too: the line is the bound the cure gives, no longer a number chosen beside it. It is wider by that height, and master still fails it on the shipped palm, as R1 quotes.
- Found while the pictures for the random trees of the Studio were drawn again for 0.7 (#513).
