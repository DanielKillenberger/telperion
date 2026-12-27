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
- **R4:** `[inferred]` A limb whose own tip died and was carried on by a side shoot is drawn in one piece.
- **R5:** `[inferred]` No parameter comes, goes or moves, and the date palm grows as before.
- **R6:** `[inferred]` A test that held one named tree to a bar asks a fixed run of seeds. No tree's own bar moves, and the share that may miss it is measured on the grower before the change.
- **R7:** The owner has seen the trees before and after and says yes (host, 27 Dec 2026). **Not met yet.**

## Boundaries

- The wall stays, under its own name (`Wall`, `grow/pass2.rs`): where `apicalControl` is over 0.55, side branches all but stop at a set distance from the trunk. The Norway spruce needs it: without it one of 250 years is 43 to 48 m wide, with it 13 to 17 m (four seeds).
- The far Sargent cherry stood past its bar before this change and is held where it stood.

## Decision Context

- The wall is named and described in `docs/pipeline.md`, "The wall", with the forest inventory figure whoever refits the spruce should start from.
- Every tree but the date palm changes, so the digests in `retire_bit_identity.rs` were taken anew.

## Open Questions

- **Does the owner accept the look?** *(owner: Daniel)*
