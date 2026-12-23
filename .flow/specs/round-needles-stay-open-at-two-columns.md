---
id: round-needles-stay-open-at-two-columns
title: Round needles stay open at two columns
---

# Round needles stay open at two columns

## Goal

A Scots pine needle has thickness and is lit as one surface from every side. GitHub issue #320 reported a hard diagonal change of shade across the first needle; the owner, 23 Dec 2026: "have a subagent verify this and if it's real produce a fix".

## Findings (23 Dec 2026, on `7050f9883`)

Evidence: `.flow/evidence/round-needles-stay-open-at-two-columns/RESULT.md`.

- The issue's script gives the issue's numbers: 862 of 3,352 triangles with a corner normal against the face at 2 columns, 0 of 4,864 at 4.
- Cause: `outline::section` rolls the strip into a closed loop. At roundness 1 and 2 columns it is sampled at the top, the bottom and the top again. The needle is a ribbon of two sheets that lie on each other and face opposite ways, and it has no thickness edge-on.
- It shows in three.js with the adapter's own material, in the Studio renderer and in Unreal.
- Of the 12 shipped presets only the Scots pine has it, in its three nearest levels. The Norway spruce sets 4 columns. The date palm (roundness 0.38) is an open V already.

## Acceptance Criteria

- **R1** A test fails on the base because the two edges of a round two-column needle coincide, and passes with the fix, at every roundness from 0.5 to 1 and in every level of the pine's shoot.
- **R2** Needles are drawn from the open upper side, the keel side and edge-on, before and after, in the Studio renderer, three.js and Unreal. The open side is lit as the needle's own upper face: nothing black inside and no face missing from culling, in three.js, GLB and Unreal alike.
- **R3** The whole pine at its preset age is drawn near, middle and far, before and after, with no visible step where the three nearest levels hand over to the two farthest.
- **R4** The other eleven presets are byte-identical, held by `retire_bit_identity.rs`.
- **R5** Frame time, triangles and build time are stated for the pine from matched pairs of runs, with the spruce as the unchanged control.
- **R6** The description of `/element/crossSegments` says what 2 columns mean on a round needle.

## Boundaries

- No species branch, no patch in `packages/three`, the GLB export or the Unreal plugin. Leaf outlines there belong to `leaves-keep-their-outline-in-three-js-and-in-exported-models`.
- Known remainder: about 212 small triangles of the pine's finest shoot lay on another one before this change and 216 do after it, where the peg, the rachis and the leaflets' stalks meet. They are caps inside a joint, not needle faces. They stay as they are.

## Decision Context

- Host, 23 Dec 2026: build the open keel. A Scots pine needle is half-round, so the open lower half is closer to the real needle than a tube, and four columns cost 39 to 56% more frame time on the pine.
- Source: needles of the subgenus *Pinus* "have semicircular or triangular cross-sections", and *P. sylvestris* carries two in a bundle (https://pmc.ncbi.nlm.nih.gov/articles/PMC9963322/). That the flat side is the upper one, turned to its twin, is inferred from two half-rounds sharing one bundle; the source does not say it.
- Two columns give three points across. From roundness 0.5 to 1 the two edges pass the seam and part, by degree, until they are the needle's two sides and the third point is its keel. The front of the strip stays the blade's own upper face, so it takes the front leaf colour and the keel the back one.
- Rejected: at least 4 columns on every round needle (the cost above). Rejected: 4 columns with fewer sections along the needle; the shoot came out at 8,240 to 9,696 triangles.
- Rejected: opening the other way, toward the lower half without crossing the seam. The edges would swap sides between roundness 0.5 and 1 and coincide once on the way.

## Friction

- `headless` prints a triangle total that counts every shoot at the finest level, so it cannot show which level is drawn (10 minutes). Proposed: print the renderer's level counts there. For the owner to place.
- `scripts/ue-visual-qa.sh --leaf-detail` has no camera onto a needle's upper face and shows its underside nearly black, which reads as a fault (15 minutes, five temporary cameras). Proposed: one shot with the shoot tipped to the camera. For the owner to place.
- Waits for memory and the one graphics card, and the command guard on paths outside the repository: this machine, nothing to fix here.
- A frame-time chain passed the 600 s foreground limit, and the public way to build one needle was not obvious (`pipeline::executor::element`): 10 minutes together, nothing to fix.

## Open Questions

- None.
