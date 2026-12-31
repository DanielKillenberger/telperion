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

[R1 and R2 measurements and checks](../evidence/library-portraits-keep-the-tree-s-seasonal-colour-and/RESULT.md) cover both dates, controls and the Library dialog.

## Outcome QA

31 Dec 2026. Opus 5.6 passed `de8eb4d5e580482f57114c4219e08f03b3b7b3d9`. The portrait issue (P) is now minor. QA inspected the 180 and 512 px comparisons. The builder checked the Library dialog at 1280×900, 390×844 and 375×812. See [hornbeam](../evidence/library-portraits-keep-the-tree-s-seasonal-colour-and/hornbeam.jpg), [spruce](../evidence/library-portraits-keep-the-tree-s-seasonal-colour-and/spruce.jpg) and [controls](../evidence/library-portraits-keep-the-tree-s-seasonal-colour-and/controls.jpg).

June still looks darker and flatter than the whole view. Tiny fruit can fall between samples and the flowering cherry looks brighter. Timings were mixed, so there is no speed claim.

## Friction

The host closed four reports on 31 Dec 2026.

- Literal filenames resolved the command guard rejection in about 30 seconds.
- Current renderer bindings resolved the stale fixture in about a minute.
- A cold build of four modules cost six minutes. Reuse a warm checkout and limit local portrait diagnostics to the core and renderer. Keep the full build for final integration.
- Looking up the local font with `fc-match` took ten seconds. No repository change was needed.
