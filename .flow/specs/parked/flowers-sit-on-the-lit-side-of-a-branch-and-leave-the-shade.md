---
id: flowers-sit-on-the-lit-side-of-a-branch-and-leave-the-shade
title: Flowers sit on the lit side of a branch and leave the shade green
---

## Goal

A tree that flowers along its branches shows structure: white on the lit upper side of each branch, green leaf below it and between one branch and the next, and few flowers low and deep in the crown. Today the flowers sit all round the wood and the whole crown turns evenly white.

## Background

- Owner on the hawthorn, 24 Dec 2026: "flower structure too random doesn't match the actual one. now flowers on lower branches and clearly following along branches in almost sausage like subtle ways", and on the next version: "too many flowers don't see leaves. No visible structure to the flowers".
- Swept on the hawthorn by the species worker (`.flow/evidence/pilot-ten/DIFFERENCES.md`, branch `species/pilot-ten-four`): no bloom, form or canopy row gives rolls in a closed crown. The flowering rows change how white it is, not where.
- Read in the code by the host: `grow/wood_buds.rs` seats side buds by the leaf spiral all round the wood, and gives every bud of a limb the same share (`Buds::share`). `grow/bloom_light.rs` takes one light value at the middle of the limb, against fixed marks: no flower bud below 10 % of the well-lit shoots' light, all of them from 30 %, for every species. Its source is the apple.
- How many flowers there are at all stays with the existing rows; the species worker lowers that number for the hawthorn at the same time.

## Acceptance Criteria

- **R1** A bud's chance to flower follows the light at the bud's own side of the wood, not only at the middle of its limb. Shown on one level branch in light from above: more flowers on top than below, by a measured share.
- **R2** How much shade a species' flower buds bear is a parameter of the species, with a source or marked as fitted. At its neutral value every shipped tree flowers as today.
- **R3** The change is continuous in both, and off where a species has no side flowers.
- **R4** Hawthorn at 58 years, three seeds, beside the owner's photograph (Stensbaek Enge): green leaf is visible between and under the white, and the lowest inner branches carry clearly fewer flowers than the top. The owner judges the pictures.
- **R5** Yoshino cherry, Sargent cherry and frangipani, before and after at the same view: no loss the owner minds.
- **R6** Build time, memory and number of flowers before and after, on the hawthorn and both cherries.

## Boundaries

- No switch per species, no drawn-on pattern, no count parameter for rolls.
- Twigs that keep to their own branch and leave a gap to the next are not part of this. The worker suspects that as a second cause; if R4 fails with R1 and R2 built, that is the next thing to prove.
- Flower form, stalks and colour stay.

## Decision Context

- 24 Dec 2026: filed as a gap of the generator, as the owner asked for every gap the parameters cannot bridge. Nobody has decided that 1.0 waits for it.
- The cause proposed here is a developmental one, light at the bud, and not a predetermined outcome (AGENTS.md, "Design principles").

## Open Questions

- Whether light at the bud is enough, or whether flowering short shoots live longer on the upper side of a hawthorn's branch. The builder looks for a source before building.
