---
id: trees-lose-their-hidden-waves-and-walls
title: "Trees lose their hidden waves and walls"
after: [a-norway-spruce-is-as-full-as-a-healthy-one-in-the-open]
---

Written on 27 Dec 2026 from the finished branch: its commits, the changelog and `docs/pipeline.md`. The branch came without a spec, so these criteria describe what was built. They were not agreed before it.

## Goal

A tree's shape comes from its parameters, its light and its wood. The grower also held rules nobody could see or set: a wave laid over every trunk, branching that changed in set years, and a second reward for the bright side. They go.

## Acceptance Criteria

- **R1:** `[inferred]` No sine wave is laid over a trunk. `wanderRadPerM` and `wanderHi` alone set how much it wanders.
- **R2:** `[inferred]` Nothing in a trunk's branching starts in a set year: not its spacing, tilt or size, nor a tip that breaks aside.
- **R3:** `[inferred]` The brighter side of the site counts once, through the light its leaves earn by.
- **R4:** `[inferred]` A limb whose own tip died is drawn in one piece with the side shoot that carries it on, where that shoot is at least half as stout. A thinner one stays a run of its own.
- **R5:** `[inferred]` No parameter comes, goes or moves, and the date palm grows as before.
- **R6:** `[inferred]` A test that held one named tree to a bar asks a fixed run of seeds. The share that may miss the bar, and by how much at most, is measured on the grower before the change. The bars that did move are listed under Decision Context.
- **R7:** The owner has seen the trees before and after and says yes (host, 27 Dec 2026). Met the same day: "Yes, as good as before."

## Boundaries

- The wall stays, under its own name (`Wall`, `grow/pass2.rs`): where `apicalControl` is over 0.55, side branches all but stop at a set distance from the trunk. The Norway spruce needs it: without it one of 250 years is 43 to 48 m wide, with it 13 to 17 m (four seeds).
- The far Sargent cherry stood past its bar before this change and is held where it stood.

## Decision Context

- The wall is named and described in `docs/pipeline.md`, "The wall", with the forest inventory figure whoever refits the spruce should start from.
- Every tree but the date palm changes, so the digests in `retire_bit_identity.rs` were taken anew.
- **Bars that moved,** each measured on both growers:
  - A cut cherry's twigs may stand up to 23.7 µm off their limb, 23 before (`cut_years_tests.rs`). Over seeds 1 to 96 the worst is 23.3 µm, 23.7 before, and the next 21.3, 14.9 before. One tree is over 23 on either grower; 18 are over 1 µm, 11 before.
  - The crown figures of Telperion and Laurelin on seed 42 were measured anew. The highest first-order limb of seeds 1 to 24 stands at 8.56 and 8.70 m on average, 7.63 and 8.67 before (`old_tree_tests.rs`).
  - The steps the Studio's species walk allows on seed 42 were measured anew, five wider and the rest the same or narrower (`tree-space-walk.test.ts`). Over 1,200 walks of seeds 1 to 12, 34 % step over 1 % in leaves, 33 % before; the mean step is 0.0089, 0.0090 before.
    Telperion's height had no bound of its own, only the 1 % every species keeps, and now has two. It is 32.657 m, 32.354 before; a millionth of the way to another species it becomes:

    | Towards | Now | Before | Bound |
    |---|---|---|---|
    | oak | 32.168 m (-1.50 %) | 32.337 m (-0.05 %) | 1 → 1.5 % |
    | Japanese maple | 32.201 m (-1.40 %) | 32.331 m (-0.07 %) | 1 → 1.5 % |
    | cherry | 32.176 m (-1.47 %) | 32.318 m (-0.11 %) | 1 → 1.5 % |
    | beech | 32.291 m (-1.12 %) | 32.281 m (-0.23 %) | 1 → 1.2 % |

    That is chance of the seed. Towards oak, beech and cherry on seeds 1 to 12 its height steps 0.41 % on average, 0.48 before, and over 1 % in 3 walks of 36 on either grower. Its leaves, 112,545 now and 113,563 before, may step 2 % towards oak, maple and cherry: 1.65, 1.91 and 1.45 % now, 0.49, 0.44 and 0.13 before.
  - A stroke must turn seven in ten of the chains of short pieces by half a degree, not each of four named trees' (`chain_tests.rs`). Of 48 cut spruces' chains 113 of 131 turn that far (86 %), 111 of 127 before (87 %); of 96 cut cherries' all 37, 36 of 38 before. The stiffest turns 0.06 degrees, 0.06 before. The test asks eight spruces and a cherry, whose own are 19 of 24. Each chain still turns as it does in one run, to a hundredth.
  - What a young tree's steps of detail may miss of the tree (`three-steps.mjs`), by its rule of ten trees, drawn with both growers; of the cherries only five or six:

    | Step | Read | Before | Now | Bound |
    |---|---|---|---|---|
    | birch, 1.13 m | light with the sun | 1.02 | 1.09 | 1.10 → 1.16, for the mean of three trees |
    | birch, 1.60 m | least cover from a side, lowest two trees | 0.855 | 0.858 | 0.86 → 0.85 |
    | bare oak, 1.60 m | cover | 0.963 | 0.960 | 0.95 → 0.91, for the mean of three trees |
    | bare oak, 1.13 m | cover | 0.977 | 0.971 | 0.95 → 0.93, for the mean of three trees |
    | cherry, 1.13 m | least cover from a side, lowest two trees | 0.879 | 0.880 | 0.90 → 0.87 |
    | spruce, 0.40 m | light against the sun, on a card | 0.91 | 0.94 | 0.90 → 0.88, for its seed |

    The birch's light is the one that got worse. The bare oak is drawn from the shipped seed: a step moves the topmost twig past the bar on 3 oaks of 10, 7 before, and on the seed used until now.
- **Oak 1 for oak 42** in the native harness's felled tree (`ffi_smoke.cpp`): 11 of 24 oaks meet all its checks on either grower.

## Friction

- `three-steps.mjs` could not survey one step over many seeds on the card, which cost about an hour and a half: proposed, a line in the open spec `the-grown-trees-steps-are-measured-in-parts-of-ten-minutes`, for the host to decide.

## Open Questions

None.

## Two drawing tests after the joining (27 Dec 2026)

Both pass on master e7e266674 and failed on the joined head 2f627c059, each alone on the same card. No bar moved but the one row named here.

- **A far oak's outline (`bark_displacement`).** At 13 m a pixel spans 36 mm, so the mesh follows no ridge (`bark_mesh_follow` is 0) and the outline cannot move. The fault was the test's: its mask read colour, and a pixel the wood fills a tenth of could pass its limit by the bark's own shade, by 3 of 255 at most. Of seeds 1 to 24, 7 oaks had such a pixel on master and 11 joined. The far view is now drawn black, as `far_cover` reads cover, and any pixel that differs counts: 0 on all 24 oaks. The test asks seeds 4 and 7 and allows none. With a relief that never fades it stops at oak 4, 376 of whose 3,366 black pixels move.
- **The small wood's leaf depth (`cost_tests`).** Counted after each join, the row rose with this change: 2,304 to 2,428 thousand vertices, 1,861 to 1,979 thousand triangles. It is one tree, the spruce of 20 years before the eye: 2 % fewer vertices at the finest, 8 % more as a forest begins, 126 thousand. The other seven even out. By the file's own rule, 4 to 7 % over the count, the row goes from 2,410 and 1,945 to 2,530 and 2,060 thousand. From high the same pass fell by 2 % and its row goes from 53 and 28 to 52 and 27.
