---
id: studio-tree-space-explorer
title: Studio Tree-Space Explorer
---

## Goal

Let a Studio user learn what makes two or three species different by moving between their presets and seeing the tree, trait values and distances from A change together (owner, 13 December 2026).

## Acceptance Criteria

- **R1:** Offer all shipped presets on a two-tree line and three-tree triangle. Support dragging, clicking, vertex snaps and keyboard nudges. Clamp weights to the simplex and show them on the viewport.
- **R2:** Blend numeric rows by weight with exact endpoints, deterministic discrete choices and a fixed specimen seed. Coalesce expensive builds while updating the controls immediately. Surface generator refusals.
- **R3:** Show only differing traits in normalized swing order with names, group, vertex positions, live marker, value and delta from A. Highlight a selected row and explain the empty case.
- **R4:** Transfer a point into editable, shareable Studio dials. [inferred] Leaving the explorer without taking the point preserves the prior edit.
- **R5:** Verify math and recipe handling in Vitest and inspect both modes live at 1280×900 and 390×844 with no overflow or console errors. Record compact evidence, independent review and full gate results for a draft PR.

## Boundaries

Studio only. Keep the generator, renderer, preset data, package versions and changelog unchanged.

## Decision Context

On origin/master 3cc8b1823, GrowerDev submits through latestBuild and stageRun. Stage.setTree is synchronous. Keep that one growth pipeline and defer expensive submissions during movement. Use the generated PARAMETERS metadata and presetToParams, with A as the reset and recipe base. The schema describes bounded angular measures and separate color channels, with no logarithmic dial or enum type. Blend in authored units, round counts and whole years, and treat switches and optional presence as discrete.

## Open Questions

None.
