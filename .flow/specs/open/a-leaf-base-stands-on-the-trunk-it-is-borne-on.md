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

## Acceptance Criteria

- **R1** `a_base_stands_on_the_stretch_of_trunk_it_is_borne_on` (`crates/telperion-core/src/suite/leaf_bases.rs`) is green. It is red today: "158 of 256 bases end off their trunk, by up to 5.16 m".
- **R2** At tropism 0 and wander 1.2, none of 24 seeds pushes a base by a girth or more. Today 10 do.
- **R3** The date palm and the windmill palm as shipped keep every base where it is, at 24 seeds each, compared before and after. A base that moves is named with its distance.
- **R4** The tests of #473 stay green as they are: no base sinks into the trunk that turns under it.
- **R5** The palm of the smallest recipe is drawn before and after from two sides, and somebody who did not build the cure looks at both.

## Proposed cure, not approved

`swing` asks only the stretch of stem near the base: it walks from the bearing node up and down the stem, and stops where the stem first leaves the base's own height. A stretch that returns to that height later is another part of the trunk. This adds no row and no limit, and it asks fewer segments than today.

Two things are unknown. Whether a trunk bent so sharply that it is level with a base for a long way still pushes too far under this rule; R2 decides that. And whether a base standing in the bend may then pass through the other limb of the trunk. That would be wood touching wood, which the trunk itself does there already.

## Boundaries

- No change to how the trunk wanders or bends. A palm that lies on the ground is an ugly tree, not a broken one.
- No clamp on the push and no cap on wander: either would hide the cause.

## Decision Context

- The host asked for the cause, the spec and a red test, and holds the cure until it has answered (29 Dec 2026).
- Found while the pictures for the random trees of the Studio were drawn again for 0.7 (#513).
