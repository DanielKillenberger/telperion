---
id: a-trunk-can-carry-spines
title: A trunk can carry spines
---

## Goal

A silk floss tree's trunk is studded with stout cones, as a young kapok's and a honey locust's are. The generator can harden leaflets into spines at a frond's base, but it has nothing that grows on the bark.

Who asked: the owner wants 200 audited species in 1.0 (23 Dec 2026); the quality check refused silk floss tree (183) because its trunk is smooth.

## Background, checked in the code on 23 Dec 2026

- Spines exist only as acanthophylls, leaflets at a frond's base (`canopy/params.rs`). No parameter for prickles on bark was found by search.
- Cause in the plant: prickles are outgrowths of the bark's own cork, laid down while the axis is young. They spread apart as the trunk thickens, and wear off with age in some species.

## Acceptance Criteria

- **R1** Continuous parameters with a developmental meaning: how densely young bark forms prickles, how large they grow, and how long they last as the axis ages. At zero density every shipped preset is unchanged, byte for byte.
- **R2** As the trunk thickens the same prickles move apart and never slide; a prickle sits on the bark at every age, never floating.
- **R3** Different seeds differ in arrangement, and the arrangement never reads as a grid.
- **R4** They are drawn in the Studio, three.js, Unreal and exported models through the one pipeline, with a measured cost, and fade with distance without a jump.
- **R5** Silk floss tree gets sourced values and stills beside photographs of the same part; the quality check judges it again. Kapok gets them only where a source gives them for its age.

## Boundaries

- No species branch. Thorns that are hardened shoots (hawthorn, honey locust's branched thorns) are another organ and are not built here.

## Decision Context

- 23 Dec 2026, host: after the fan palm spec. If it is not finished in time, silk floss tree is replaced in the 200 and 1.0 does not wait for this.
- 23 Dec 2026, quality check, proposed for after 1.0 and not yet approved by the owner: also European blackberry (45, both judges: "canes should be visibly thorny") and dog rose (24: "conspicuous hooked prickles should occur"). In both the prickles sit on thin canes, and the rose's are hooked. The goal and R1 to R5 speak of a trunk, so a build could pass and leave both species smooth. Proposed: R1 and R2 also hold for thin canes, the prickle can be hooked by degree, and R5 adds these two species.

## Open Questions

- Whether geometry or the bark's own relief carries the small ones at a distance.
