---
id: the-base-of-a-dead-leaf-frays-into-fibre-around-the-trunk
title: "The base of a dead leaf frays into fibre around the trunk"
---

## Goal

A palm's leaf sheath is a woven sheet of fibres. When the leaf dies the soft tissue rots, the fibres stay on the trunk as a loose dark mat, and the stubs of the stalks stick out of it. Today a dead leaf leaves only its stub (`/canopy/leafBases`), so the trunk between the stubs is bare wood.

Found by the tree check on 24 Dec 2026. Parameters cannot reach it; the tries are below.

## Acceptance Criteria

- **R1:** On the windmill palm at 17 years, seeds 4, 104 and 204, the trunk between the stubs is covered by loose dark fibre and its outline is ragged, beside the photograph from Oregon (30 January 2015).
- **R2:** `/canopy/stemFibre` (share, 0 to 1), `/canopy/stemFibreLength` (metres) and `/canopy/stemFibreWear` (share lost toward the foot) act by degree on every tree with a crown of fronds. They cover the wood between the stubs and break the trunk's outline. At 0 every shipped preset's tree is as before. They replace `leafBaseFibre`, which this line named first (host, 27 Dec 2026): one organ serves palm and tree fern.
- **R3:** The tree of the evidence is drawn again beside a photograph, and the fault is gone.

## Boundaries

- No species or template branch, in the grower or the renderer.

## Decision Context

- Cause, not shape: The fibre is the leaf's own sheath, left when the rest decays, so its amount follows from the leaves the stem has shed; nothing is painted on.
- An organ that exists: The retained leaf base is the organ and exists, with its place, age and weathering. It lacks the sheath tissue. Widening the base to close the trunk gives smooth scales (iteration 19), not fibre.
- Different seeds: Yes: each base has its own place and age, and the fibre frays differently at each.
- 24 Dec 2026, Chinese windmill palm (174), 17 years, seeds 4, 104 and 204: B:major:Exposed woody trunk lacks the thick shaggy covering of interwoven brown fibres The try that comes nearest: `.flow/evidence/the-base-of-a-dead-leaf-frays-into-fibre-around-the-trunk/try-six-palm-19.jpg`, tune session six-palm.

| Row | Tried | Moved | Why it does not reach the tree |
|---|---|---|---|
| `/canopy/leafBases` | 0, 64, 192, 256 | branch_count 41 to 297 (was 297); nodes 1.98e+03 to 2.49e+03 (was 2.49e+03); stored_branch_runs 41 to 297 (was 297) | sets how many stubs there are; the wood between them stays bare |
| `/canopy/leafBaseLength` | 0, 2.5, 7.5, 10 | branch_count 41 to 297 (was 297); crown_width_height_ratio 0.225 to 0.655 (was 0.655); height_m 4.39 to 12.8 (was 4.39); nodes 1.98e+03 to 2.49e+03 (was 2.49e+03) | longer stubs become bare wooden poles, not fibre |
| `/canopy/leafBasePitch` | 0, 45, 135, 180 | the shape, no metric | turns the stubs up, out or down |
| `/canopy/leafBaseWidth` | 0, 0.5, 1.5, 2 | the shape, no metric | closes the trunk with smooth scales, as on a date palm; nothing hangs or frays |
| `/canopy/leafBaseFlatness` | 0, 0.25, 0.75, 1 | the shape, no metric | changes the section of a stub |
| `/canopy/leafBaseWeathering` | 0, 0.25, 0.75, 1 | the shape, no metric | wears the lower stubs away and shows more bare wood |
| `/material/furrowStrength` | 0, 0.25, 0.75, 1 | the shape, no metric | shading on the bare wood |
| `/material/barkGrainStrength` | 0, 0.25, 0.75, 1 | the shape, no metric | streaks painted on a smooth cylinder; the outline stays clean |

- 28 Dec 2026: the organ exists, built with the tree fern's trunk. R1 was run on the library's windmill palm, seeds 4, 104 and 204: a share of 1, 0.35 m and no wear cover the trunk and make its outline ragged; a wear of 0.4 leaves bare wood in view. Pictures: `.flow/evidence/ferns-are-tree-ferns-without-a-trunk/tree-fern-trunk-before-after.jpg`. The Oregon photograph was not at hand, so R1 and R3 wait for the host's eye beside it. The host judged the fibre good on 28 Dec 2026. The library's own rows are not changed yet.
- The amount of fibre does not yet follow from the leaves the stem has shed: the share is a property of the stem.
