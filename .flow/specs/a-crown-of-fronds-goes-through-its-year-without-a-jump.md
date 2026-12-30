---
id: a-crown-of-fronds-goes-through-its-year-without-a-jump
title: A crown of fronds goes through its year without a jump
---

## Goal

A tree fern whose year is played in the Studio (Play Year) stands still for eight of the twelve pictures, and in the ninth it is another plant: half its fronds are new, as many are gone, and the rest have turned about the trunk. Palms do the same, a little less. A crown shall change by degree, as it grows.

Who asked: the host, 30 Dec 2026.

## Acceptance Criteria

- **R1:** Played through its last year in 240 steps, no frond of a tree fern, a date palm or the windmill palm comes or goes with more than a tenth of a whole frond's length in one step. The test is `a_years_fronds_come_and_go_by_degree` in `crates/telperion-core/src/pipeline/foliage/rosette/year_tests.rs`.
- **R2:** In no such step do the tips of the fronds move by more than 3 % of a frond on average, measured from each frond's foot. The test is `a_new_shoot_turns_no_crown` there.
- **R3:** At whole ages no crown has other fronds than before. `[inferred]` It may stand turned about its stem. A tree without fronds is the same to the byte.
- **R4:** Six pictures across the jump, before and after, of the tree fern and of one palm.

## Boundaries

- The core only. No new parameter, no change in the renderer or the Studio, and no change to how many pictures Play Year shows.

## Decision Context

**Measured** on master a00abaabf, 30 Dec 2026, on the tree fern of `ferns-are-tree-ferns-without-a-trunk` (`tree-fern.json`, 17 years; no start or named tree is a tree fern) and on the windmill palm's start. The buds open at age 16.731, between the eighth picture and the ninth. That one step, of 240 a year, is below. On master 5715d7ad7, on which the cure is built, both tests fail with the same figures.


| | Tree fern, before | after | Windmill palm, before | after |
| --- | --- | --- | --- | --- |
| Fronds that come at once | 18, up to 4.17 m | none | 7, up to 0.62 m | none |
| Fronds that go at once | 18, up to 4.05 m | none | 7, up to 0.56 m | none |
| A frond's tip moves, at most | 5.63 m | 0.29 m | 0.50 m | 0.03 m |
| and on average | 2.42 m | 0.03 m | 0.36 m | 0.02 m |
| Leaf area | -3.5 % | under 0.5 % | +2.6 % | under 0.5 % |
| Trunk top | +2 mm | +2 mm | +3 mm | +3 mm |

In every step before it nothing moved at all. The trunk never jumped. After the cure the fern's largest movement is a dying frond that sinks against the trunk, and it is a quarter as large in steps a quarter as long, so it is no jump.

**Two causes:**

1. *The crown's clock stood still.* The crown is written to make its fronds through the year, from the age of the tree it is drawn in (`Year::age`). The tree was given the number of its springs instead, a whole number, so a year's fronds were all made on the day the buds opened. The year now has the tree's age, and what counts springs (fruit that stays for years) reads them under their own name.
2. *The crown turned about its stem.* Its spiral began on the side its stem leans to. On a stem one degree off upright that side means nothing, and each year's shoot leans another way: the crown, the boots and the trunk's fibre turned by 8 degrees on the fern and 21 on the palm at once. It showed only once the first cause was gone. The spiral now begins on a side of the world, tilted as the axis is. The boots down the trunk already carry it from the crown that way, for the same reason.

**What follows:**

- Fronds come from one birthday to the next, evenly over 226 days, and each takes 139 to open. That is the crown's own calendar as it was written. The named trees have their birthday in midsummer, so most fronds come in autumn and winter, not in a flush in spring.
- Every crown of fronds stands turned about its stem from where it stood, at every age. Its fronds, their lengths and their order are the same.
- Grow In and an engine that draws a tree within its year show the crown by degree too. This follows from the code; it was not looked at.
- `wood_that_touches_at_the_cut_is_one_stem` counts four pieces of wood where the saw meets the date palm, not three, for the boots stand elsewhere. That they are one stem is what it asks, and that holds.
- `a_fruit_swells_beside_the_others` asked how deep the deepest two fruits of one coconut lie in each other. With the crown turned that tree missed the bar (0.165 for 0.14). It is chance: over seeds 1 to 24 master misses it on 11 trees and the cure on 8, and the mean share of overlapping pairs falls from 0.35 to 0.31 %. The test now asks those 24 trees, with the same bar. A law with four sizes for twelve, turned down in #582, fails on all 24.
- Seven presets without fronds, 12 years old, are the same to the byte (beech, spruce, pine, birch, oak, maple, cherry).

## Weak spots

- When the buds open the crown still tilts at once by the angle between two years' shoots: 1.7 degrees on the windmill palm, 1.6 cm at the tips. The axis is read off the last piece of stem, however short. Reading it over a length would cure that and change crowns at whole ages a little. Left (host, 30 Dec 2026).
- A frond takes its dead colour at once, halfway through its last place in the living crown. Left (host, 30 Dec 2026).
- A leaf changes its colour when the tree's list of leaves is sorted anew, seen on the palm's fans in both rows of the pictures. Its tone goes by its place in the list (`vary_ch` in `foliage.wgsl`). It is older than this change and gets work of its own (host).

## Open Questions

- **Shall a tree fern's fronds come in a flush in spring?** Real ones do, palms mostly do not, so it would be a row with a source. Not now. *(owner: host)*
