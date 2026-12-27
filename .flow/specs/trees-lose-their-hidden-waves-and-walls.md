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
  - A cut cherry's twigs may stand up to 23.7 µm off their limb, 23 before: over 96 seeds the old grower had one at 23.7 (`cut_years_tests.rs`).
  - The crown figures of Telperion and Laurelin on seed 42 were measured anew. The highest first-order limb of seeds 1 to 24 stands at 8.56 and 8.70 m on average, 7.63 and 8.67 before (`old_tree_tests.rs`).
  - The steps the Studio's species walk allows on seed 42 were measured anew, five wider and the rest the same or narrower (`tree-space-walk.test.ts`). Over 1,200 walks of seeds 1 to 12, 34 % step over 1 % in leaves, 33 % before; the mean step is 0.0089, 0.0090 before.
  - A stroke must turn most of the chains of short pieces by half a degree, not each of four named trees' (`chain_tests.rs`). Each chain still turns as it does in one run, to a hundredth.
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
