---
id: library-portraits-keep-the-tree-s-seasonal-colour-and
title: Library portraits keep the tree’s seasonal colour and foliage texture
after: [webgpu-library-thumbnails]
---

## Goal
Make library cards show the species and season that visitors will open. Daniel requires 200 high-quality audited species for 1.0. The first MCP pilot exposed a shared card issue.

## Acceptance Criteria
- R1 Reproduce the September mismatch using the repaired hornbeam at seed 5. A second standard render reproduced the same copper upper crown while the tree showed yellow. Isolate the cause and correct the shared painter. Verify June and September against matching whole views, compare representative yellow, red, purple, green and needle controls. Preserve natural variation. Assess the bead-like texture at actual card size.
- R2 Test the observed defect and existing portrait contracts, measure cost against baseline, inspect real desktop and phone cards. Supply side-by-side evidence for independent Opus QA and report residual gaps.

## Boundaries
No species exceptions, recipe, date or seed substitutions, hand correction, new rendering pipeline, external publication or changes to stored public cards. Keep private recipes and raw reference photos off the forge.

## Decision Context
31 Dec 2026. Opus passed the repaired tree on three seeds but found a major portrait fault in #624. The shared raster uses height for sky exposure and warm lighting. Their separate effects are unverified. Astra implements, Opus judges outcomes. No code review.

## Open Questions
Which inputs account for the colour shift and loss of detail?
