---
id: a-grown-tree-s-leaves-sit-the-way-its-species-says
title: "A grown tree's leaves sit the way its species says"
---

## Goal

Every species states how its leaves sit on the shoot, and a grown tree ignores it. A ghost gum's or a weeping willow's leaves therefore stand up instead of hanging. Make grown trees read those parameters.

Found by the species builder on 23 Dec 2026 and checked in the code by the host: `place_carried_sprays` (`pipeline/grow/foliage_pack.rs`) places the leaves of every grown tree from fixed numbers, forward along the twig, off the wood and up to the light. Its caller (`pipeline/drawn.rs`, `carried_sprays`) never passes `upward`, `outward`, `forwardLean`, `leanRise`, `divergence`, `leafSplay` or `size`. The rows are read in `foliage/station.rs`'s `axis`, which grown trees do not pass. Shipped presets set them: `upward` runs from -0.83 to 0.37.

Repro: silver birch, seed 1, with `/canopy/upward` 1 and -1 gives the same file. The same for `/canopy/cauline` 0.25 and 0.75 (`plan/carried.rs` only asks whether it is zero).

## Acceptance Criteria

- **R1:** On a grown tree, `upward`, `outward`, `forwardLean` and `leanRise` turn the leaf by degree, through the one documented law, and the fixed numbers in the placement are gone. A test on a grown silver birch is red on master and shows the mean leaf direction moving steadily with each row.
- **R2:** `cauline` between 0 and 1 changes the share of leaf-bearing wood that bears leaves, by degree, with 0 and 1 as today.
- **R3:** For `divergence`, `leafSplay` and `size` the builder first reports to the host what each would do on a grown tree and which law already says the same. The host decides per row: read it, or remove it with a migration. None stays accepted and silent.
- **R4:** A test walks every `/canopy` row on a grown tree and fails when a row that is not marked dormant for that tree changes nothing, so this cannot return unseen.
- **R5:** The twelve shipped presets and a sample of twenty library species are drawn before and after, close and whole. Where the species' stored value now looks wrong against its photographs, its rows are fitted again and the reason is written down. The willow's and the ghost gum's leaves hang.
- **R6:** Leaves stay attached to the twig: petiole bases are where they were, and needle shoots stay on their twig.
- **R7:** Leaf count, growth time and memory do not change by more than 2 percent at unchanged `cauline`.
- **R8:** `species_measure` counts stems that began as side shoots at the ground. On a tree with many stems from the ground, the thickest stem at breast height is the one reported (crape myrtle: 21 cm, where it reads 9 cm today).

## Boundaries

- No new parameter. The existing rows already state the cause; what is missing is that the grower reads them.
- No species or template branch.
- Leaves that react to wind or to dry weather are out of scope.

## Decision Context

- The three botanical checks: the rows are how a leaf stands on its shoot, not a drawn result; the organ exists and only an ignored input holds it back; seeds still differ through the shoot, the light and scatter.
- The fixed numbers came with the grown law, and the rows were left behind on the older path. It breaks the rule that each input is read by a consumer (`docs/principles.md`).
- It is needed for 1.0, because every species with hanging leaves is wrong today (host, 23 Dec 2026).
- It changes the look of many species on purpose; the bytes follow AGENTS.md, "Generator evolution".
- Whatever the placement does for paired, planar and needle shoots decides where the leaf leaves the twig. These rows decide how it then stands.

## Open Questions

- `divergence`, `leafSplay` and `size`: see R3.
