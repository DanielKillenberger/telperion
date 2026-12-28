---
id: a-tree-fern-s-coarse-steps-take-over-as-near-as-other-trees-do
title: "A tree fern's coarse steps take over as near as other trees' do"
after: [a-tree-fern-s-trunk-is-shaggy-and-its-fronds-start-bare]
---

## Goal

Thirty tree ferns take 20 to 37 ms a frame, and our bar is 16.7 ms (host, 28 Dec 2026). A tree fern's coarser leaf steps stray so far from the finest one that they take over only far away, so nearly every fern in view draws millions of leaf triangles. The steps stay close enough to take over where other trees' do. Two faults of its look, left by the trunk's pull request, are mended with it.

## Acceptance Criteria

- **R1** [host] **Steps that take over nearer.** The finest step ends within 8 m, where today it ends at 18 m. The second ends within 21 m and the third within 42 m, as the oak's do. The 8 m are the builder's proposal, between the oak's 5 m and today. The leaflet keeps its area on every step within the bounds `pinna/tests` holds.
- **R2** [host] Thirty tree ferns with the usual thinning draw in 16.7 ms or less at both camera heights of `fern_cost.rs`, measured on a quiet machine beside the version before. The card is named.
- **R3** [host] **Dead fronds hang close to the trunk,** each at its own angle, as in the photograph from Lane Cove River. Today they make an even tent, all at one angle.
- **R4** [host] **Small leaflets are slim at their foot.** Close by they read as leaflets, no longer as a wavy ribbon.
- **R5** [host] The sword fern and the date palm look as before. The male fern looks as before up to 8 m, and like a fern beyond. The 12 shipped trees are byte for byte as they were.
- **R6** [inferred] No step pops in motion: a walk from 3 m to 100 m is looked at in the live page.

## Boundaries

- No species or template branch, and no cap on leaflets.
- The number of leaflets stays (host, 28 Dec 2026): the cost of the finest step was accepted.
- Wool and leaflets that curve toward the tip stay in `a-tree-fern-s-trunk-is-shaggy-and-its-fronds-start-bare`.

## Decision Context

Measured on 28 Dec 2026 on an Apple M3 Max, seed 1, with `fern_cost.rs`. "Ends at" is computed: the distance where the next step's error is half a pixel, for a full-size leaf at 1080 lines and a 40 degree view.

| Step, finest first | Tree fern, triangles a plant | Tree fern, next step's error, ends at | Male fern ends at | Oregon white oak ends at |
|---|---|---|---|---|
| 1 | 5,777,600 | 6.2 mm, 18 m | 3 m | 5 m |
| 2 | 993,600 | 8.5 mm, 25 m | 7 m | 21 m |
| 3 | 395,600 | 16.6 mm, 49 m | 11 m | 42 m |
| 4 | 36,800 | 33.2 mm, 99 m | 22 m | |
| 5 | 18,400 | | | |

Read in the code:

- The finest step's successor (`Steps::plain` in `foliage/pinna/pinnule.rs`) keeps two rows of a small leaflet and so drops all its lobes at once. The 6.2 mm are the lobes' depth.
- Every step is held to at least twice the error of the finer one (`foliage/pinna.rs`), so the 8.5 mm of the third step set the 17 and 33 mm of the two after it. A better third step mends three.
- A tree fern's leaflet is 1.5 m long before scaling where a male fern's is 0.14 m, so one error in shares of the leaf is about ten times as many millimetres.
- `skirtPitch` is one angle for every dead frond. A draw of its own for each was tried in the trunk's build and taken out: it swung the accepted sword fern's one dead frond to the other side. The cause to build on is time: a stalk withers, loses its stiffness and comes to rest against the trunk.
- With a third division a small leaflet is as broad as the room beside it (`rank` in `pinnule.rs`). Near a leaflet's foot, where it is short, that makes it nearly round.

## Decisions

- 28 Dec 2026 [host]: a leaf that divides is never merged into a plain one, whatever the number; 2,048 stays for simple leaves. Built: its leaflets are all kept, and groups take their place only where a whole leaflet is a few pixels long.
- 28 Dec 2026 [host]: R2 stays at 16.7 ms. The builder reports where the rest of the time goes before building for it.
- 28 Dec 2026 [host]: R3 and R4 follow in a change of their own; the trunk's memory is `a-tree-fern-s-trunk-takes-a-quarter-of-its-memory`.
- 28 Dec 2026 [builder]: a divided leaf counts toward a full crown by its area in leaves of 25 cm², up to its blades. Counted by its blades alone, a male fern of 1 m² of leaf lost its accepted look at 5 to 8 m.

- 28 Dec 2026 [host]: the male fern keeps its new look beyond 8 m, decided after seeing both. R5 said "as before" at every distance.
- 28 Dec 2026 [host]: R2 is recorded as not met, and nothing more is built for it here. Tree ferns by the hundred are no condition for 1.0. What each idea would save is in `thirty-tree-ferns-draw-in-one-frame` (parked).
- 28 Dec 2026 [host]: a wood of 300 is slower, 57 to 67 ms at eye height, since every leaflet is kept. Accepted.

- 28 Dec 2026 [builder]: R3 is one row, `skirtWilt`: a dead stalk loses its stiffness with time and bends under what it carries. A frond's angle follows from how long it has been dead, so no draw is needed and the sword fern's dead frond stays where it was.
- 28 Dec 2026 [builder]: R4 takes no row. A small leaflet laid before its axis had its strength is as slim as it is short; toward the tip it still fills its room.
- 28 Dec 2026 [host]: R3 and R4 accepted at full size. The skirt reads as fronds that died one after another, and the small leaflets by the stalk look right.

## Status

R1 and R5 are met (`.flow/evidence/a-tree-fern-s-coarse-steps-take-over-as-near-as-other-trees-do/RESULT.md`), and R6: the host's walk on the live page showed no step pop. R2 is not met and parked: thirty take 30.2 ms at eye height and 21.0 ms from above. R3 and R4 are met (`.flow/evidence/ferns-are-tree-ferns-without-a-trunk/RESULT.md`, "The trunk"). What still differs from the photograph is parked in `a-tree-fern-s-crown-has-two-storeys-and-its-dead-fronds`.
