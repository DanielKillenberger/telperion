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
- **R7:** (host, 24 Dec 2026)
  - Leaves: in full leaf, their number changes by at most 2 percent at unchanged `cauline` of 0 or 1. Between 0 and 1 `cauline` bares twigs by degree, and their leaves go with them.
  - Winter: where leaves live between one and two years, `outward` at its bounds may move the share that stays through the winter, measured at 20 to 37 percent for 28.
  - Cost on silver birch, weeping willow and European beech: peak memory at most 5 percent more, because each leaf of a broad shoot needs a place of its own (it was 2 percent). Opening in the browser, the native build, and a frame close up and at 40 m in the Studio and in three.js: at most 10 percent longer. The birch in three.js misses this. The host accepts that for now, and the cure is Daniel's decision (`DRAFT-several-leaves-an-instance.md` in the evidence).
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

## Decisions

- **R3, `divergence` (host, 24 Dec 2026):** removed, with its migration. `/traits/form/phyllotaxisRad` already turns every leaf of a grown tree. Saved families lose the row when they are opened, and the engine refuses it by name.
- **R3, `leafSplay` (host):** kept. It acts on shoots of needles and is marked dormant on broad leaves.
- **R3, `size` (host):** goes in a pull request of its own after this one, the supernatural row included. That migration must open a stored palm and a leafless tree unchanged. Until then the row is marked dormant without fronds.
- **Broad leaves (host):** each leaf is placed on its own, at the seat and size its shoot gives it. All shoots used to share one mesh in whatever direction they grew, so a leaf in it could not hang. The trial on birch, willow and beech decided it, on the lines in R7.
- **Needles (host):** the pose is built into the mesh the needle shoots share, for a level shoot that heads away from the trunk. A shoot of 144 needles placed one by one would cost far too much.
- **The spruce's rows:** the fixed numbers held its needles 30 to 57 degrees off the twig, and its own rows were never read. They now state that angle: `forwardLean` 0.67, `leanRise` 1, `upward` 0.05.
- **Detail steps:** a step that hides less than nine tenths of the finest level's sky from any one side is dropped (`foliage/steps.rs`, `thins`). The new needle angles showed that the grower's middle level could thin a shoot from one side.
- **R4 found four more rows** that no grown tree reads: `shootRadius`, `limbClumping`, `clumpSystemOrder` and `clumpNeighbours`. They are marked dormant on every grown tree. Removing them is a later decision for the host.
- **Species whose stored values now look wrong (host):** before and after pictures and fitted values are in the evidence. The choice is the owner's.
- **How far a leaf can hang (builder; accepted by the host, 24 Dec 2026):** `/canopy/upward` reaches down to -4, where it stopped at -1. On a level shoot -1 only half cancels the leaf's lean along the twig, so a ghost gum could not hang. The change is a commit of its own and is easy to drop.
- **A flowering crown (builder):** it is placed on several threads like any other. It used to run on one, which made the ghost gum's build a third longer once each leaf had its own place.
- **Which leaves outlast the winter (builder, from the review):** a leaf's draw is now the x of its side, where it was the x of its axis. A leaf tips about its side, so a hanging crown keeps the share a standing one does; before, it could lose every leaf. `outward` at its bounds still shifts that share, from 28 percent to between 20 and 37 on a birch of 1.25 leaf years. A draw off the petiole's place would not shift, and was tried and dropped: the crown sags with its leaves, so a leaf's draw changed with the season. It matters only where `leafYears` lies between 1 and 2, and no preset and none of the twenty library species does.
- **Fully splayed needles (builder, from the review):** at `leafSplay` 1 a needle opens at its own fixed angle, so the four pose rows are marked dormant there, unless the shoot is flattened or its needles pressed to it.
- **Leaf area (builder):** `species_measure` had measured one leaf of each shoot. It now measures all of them, so a birch reads 194 m² where it read 32. The drawn tree has the same triangles.
- **What else took a leaf for a shoot (builder):** three places had bounds set for a shoot, and now read a leaf as its share of one. The leaf plan and the light field count leaves, as `leavesPlanned` and `leaves` promise. The steps drawn far away (`foliage/steps.rs`) start as cheaply for five leaves as for the shoot they make. The forest's two-triangle leaf is kept where 75 cm² of leaf would cost more than 16 triangles, so the birch has it as before and the oak still does not.
