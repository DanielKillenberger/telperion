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
31 Dec 2026. Opus passed the repaired tree on three seeds but found a major portrait fault in #624. Astra implements, Opus judges outcomes. No code review.

The library uses neutral light. Warm lighting belongs to dusk. Treating height as sky exposure browned high, shaded leaves too soon. Use the grower's own sky bytes. Projected leaf area and fruit radii remove overdraw, but exposed a spruce dominated by widened twigs. The host chose to keep twig margins visible over blank pixels while only the true wood radius writes depth. This preserves bare branch connections and allows one projected leaf rule at both sizes.

## Evidence

[R1 and R2 measurements, checks and comparison sheets](../evidence/library-portraits-keep-the-tree-s-seasonal-colour-and/RESULT.md) cover both dates, controls and the Library dialog. The host owns independent Opus QA and [friction](../evidence/library-portraits-keep-the-tree-s-seasonal-colour-and/FRICTION.md) disposition.
