---
id: a-leaf-base-stands-on-the-trunk-it-is-borne-on
title: A leaf base stands on the trunk it is borne on
---

## Goal

A palm whose trunk turns back on itself is drawn with planks metres long standing out of it. The host, 29 Dec 2026: "The plank is a wood fault and not acceptable anywhere in the space." After this, every leaf base ends on the bark beside the node that bore it, however the trunk runs.

## What is known

Measured on 29 Dec 2026, on master at `cbdbaf723`.

**Cause.** `swing` in `crates/telperion-core/src/pipeline/branching/leaf_bases.rs` asks how far the stem stands out past its girth under a base, so that the base can be pushed clear of a trunk that turns at every node. It asks every segment of the whole stem and keeps each one that lies level with the base along the base's axis. On an upright trunk only the stretch at the base is level with it. On a trunk that turns back on itself, a stretch metres away is level with it too, and `Section::clear` pushes the base's bark and end out by that distance.

**Smallest recipe.** The date palm at seed 44117 with two rows moved: `tropism` 0 and `wander_rad_per_m` 0.85. 158 of its 256 bases end off their trunk, by up to 5.16 m.

**Where it shows.** The push of each base in trunk girths, the worst of 24 seeds each:

| Tree | Worst push | Seeds with a plank |
| --- | --- | --- |
| Date palm as shipped | 0.036 | 0 of 24 |
| Chinese windmill palm, the maker's start | 0.036 | 0 of 24 |
| Date palm, tropism 0, wander 0.07 to 0.6 | 0.2 | 0 of 24 at each of 6 values |
| Date palm, tropism 0, wander 0.85 | 33.2 | 2 of 24 |
| Date palm, tropism 0, wander 1.2 | 40.8 | 10 of 24 |

Wander raised to 1.12 with the palm's own tropism pushed no base past 0.29 girths, on the few seeds tried.

**Shipped trees and 0.6.2.** No shipped tree shows it at 24 seeds each, and 0.6.2 cannot: `swing` came with #473 on 28 Dec 2026, after that release. 0.7 can, for a visitor who moves both rows far.

## The cure

A base stands on the smoothed centreline, the mean of the trunk over two girths either way of its depth. The push makes up for what that mean smooths away, so only the stretch the mean is taken over, and the base's own height, can stand out from it. `swing` asks only that stretch now, by the smoothing's own constant (`MEAN`). It is no clamp on the push and no new row.

A first cure walked from the bearing node as far as the trunk stays level with the base. It left 6 bases up to 7.08 m off at wander 1.2, seed 44118: in a hairpin narrower than the smoothing the base's axis stands across the trunk, and an arm of the hairpin stays level with it for metres. With the stretch bounded the walk changed nothing, so it is not built.

Seeds of 24 with a base off its trunk, and the farthest, date palm at tropism 0, seeds 1 to 24:

| Wander | Before | Walk alone | The cure |
| --- | --- | --- | --- |
| 0.85 | 2, 9.76 m | 0 | 0 |
| 1.2 | 10, 11.85 m | 0 | 0 |
| 1.6 | 16, 10.53 m | 1, 1.04 m | 1, 0.27 m |
| 2.0 | 19, 9.31 m | 4, 4.38 m | 1, 0.35 m |
| 3.0 | 19, 6.96 m | 9, 3.42 m | 0 |

Two trees are left as they are (host, 29 Dec 2026): seed 20 at wander 1.6 and seed 10 at wander 2.0. One base in each ends 0.27 and 0.35 m past the test's line. The largest push anywhere in the table is 2.3 girths, where it was 40.8.

## Acceptance Criteria

- **R1** `a_base_stands_on_the_stretch_of_trunk_it_is_borne_on` (`crates/telperion-core/src/suite/leaf_bases.rs`) is green: at wander 0.85 and 1.2, 24 seeds each, no base ends off its own trunk. It was red before the cure: "158 of 256 bases end off their trunk, by up to 5.16 m". The host set the two values and the seeds on 29 Dec 2026; this replaces a draft that asked for no push over one girth.
- **R2** The date palm and the windmill palm as shipped are byte-identical, nodes and sections, at 24 seeds each.
- **R3** The tests of #473 stay green as they are: no base sinks into the trunk that turns under it.
- **R4** The palm of the smallest recipe is drawn before and after from two sides, and somebody who did not build the cure looks at both.

## Boundaries

- No change to how the trunk wanders or bends. A palm that lies on the ground is an ugly tree, not a broken one.
- No clamp on the push and no cap on wander: either would hide the cause.

## Decision Context

- The host asked for the cause, the spec and a red test, then approved the cure and its bound, with the smoothing's own constant and no second number (29 Dec 2026).
- Found while the pictures for the random trees of the Studio were drawn again for 0.7 (#513).
