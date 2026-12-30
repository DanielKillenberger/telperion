---
id: last-year-s-fruit-in-unreal-hangs-on-last-summer-s-twigs
title: "Last year's fruit in Unreal hangs on last summer's twigs"
after: [trees-in-unreal-bear-their-fruit]
---

## Goal

A fruit that outlasts the winter hangs in Unreal where the browser hangs it on every day until the next flowers open. Today it does so until the buds open. In the weeks between the buds and the flowers a mesh of this year's tree shows last year's fruit on this year's twigs, where it never grew.

## What was measured (30 Dec 2026, when #541 and #587 were joined)

Each fruit over a tenth of its flower's size in `GrowthSession::drawn` was looked for in the mesh of `telperion_session_build_seasonal_mesh`, laid by `telperion_fruit_places`. Every shoot that can flower does, the fruit hangs for a year, the flowers open at 0.42 of the year, the tree has had 9 springs, seed 7. The buds of these trees open between 0.20 and 0.25.

| Tree, day | Drawn by the core | Carried by a mesh built that day | Core's fruit with none within 5 cm | Farthest |
| --- | --- | --- | --- | --- |
| Cherry, shoots' ends, 0.20 | 480 | 480 | 0 | 0.03 mm |
| Cherry, shoots' ends, 0.25 | 480 | 730 | 380 | 1.24 m |
| Cherry, along the wood too, 0.25 | 1,124 | 1,565 | 352 | 0.83 m |
| Spruce, 0.25 | 211 | 222 | 183 | 0.74 m |
| Spruce, cones of 2.6 years, 0.25 | 52 | 52 | 0 | 0.08 mm |

A mesh kept since last summer and moved on to 0.25 is much closer for fruit of one year: the same number, at most 31 mm off on the cherry and 62 mm on the spruce, since the wood under it has moved a little. Its cones of years are not: 53 for 52, one of them 42 cm from any.

## Acceptance Criteria

- **R1:** `winter_fruit_hangs_where_the_core_draws_it` (`crates/telperion-ffi/src/fruit_tests.rs`) also asks the days 0.25 and 0.33, growing the session to that day first (`session.grow_to(at)`), of the mesh built on that day, and holds the bars it has in winter: the same number of fruits, within 1 mm and 1 % of a flower's size. It is red today, by the numbers above. This is the first step.
- **R2:** That same mesh, moved on to summer, shows this year's flowers and fruit where it shows them today.
- **R3:** A cut and a fallen piece keep the fruit of both years.
- **R4:** Seen in the running editor: the season moved from January to June on a tree whose fruit stays, and no fruit hops when the flowers open.
- **R5:** The added memory of the card and the frame time are measured. A tree whose fruit falls before the buds open costs nothing more.

## Boundaries

- When fruit falls, and on which twigs it hangs, is the core's rule and stays (`grow/autumn.rs`).
- The tree is still not built again when the season moves.

## Decision Context

- **The cure to try** (builder's proposal; the host put it off to this spec, 30 Dec 2026): the kept mesh carries last year's clusters beside this year's, each organ with its own year. That lengthens the list of organs, and fruit gone within a year then has to say which year it is of: the shader counts its age modulo one year (`TelperionBloomNow`), so it cannot tell the two apart. `OrganYear::comes` and `gone` already count in years since this tree began to flower, so last year's clusters could carry them less one.
- **Not checked:** whether last year's twigs can be laid beside this year's from one session without building the tree twice, and what the second list of clusters costs a big cherry.
