---
id: studio-harness-ui
title: Tree Studio for the single-tree harness
after: [fn-388-living-wood-biomechanics-smooth-grow-in]
---

## Goal

Make it easy to grow, sculpt and share a tree from the original harness.

## Acceptance Criteria

- **R1** Enter positive whole years beyond 80, drag a fine-to-wide expanding slider or pick milestones. Show engine refusals and offer the last working tree in one click.
- **R2** Keep the canvas central with a title, summary, navigation, H panel toggle and dock for growth, year, wind, seed, views and framing.
- **R3** Offer all presets, named local trees with delete, reset and copyable links, curated sculpting and fantasy controls, searchable catalogue groups with help and resets, lighting moods and renderer telemetry.
- **R4** Check type safety, harness tests and live desktop and phone layouts including an older tree. [Evidence](../evidence/studio-harness-ui/SUMMARY.md).

## Boundaries

Only the original harness and its tests. Engine, library, Grove and Landscape stay unchanged.

## Decision Context

[inferred] Open the drawer on desktop and collapse it on narrow screens to leave room for the tree. Keep the opening beech and the existing file look workflow. Share edits relative to a preset, independently of local names. The browser can represent whole years exactly through Number.MAX_SAFE_INTEGER. The engine decides which trees it can build. Main Codex builds and reviews at high effort by operator request.

## Friction

The new worktree had no matching generated modules. Checking existing artifacts cost about a minute. The standard npm prerequisites rebuilt them locally during implementation. Matching build caches would help future worktrees, a local setup issue.
