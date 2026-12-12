---
id: studio-tree-previews
title: Generated portraits for Tree Studio
after: [studio-harness-ui]
---

## Goal

Show a real sample of each tree before someone picks it.

## Acceptance Criteria

- **R1** Draw a low-resolution portrait of each preset and saved look from its actual generated branches, foliage and flowers. No species-specific geometry or baked images.
- **R2** Generate serially off the UI thread without a GPU device. Show a placeholder, then reuse pixels across tab changes.
- **R3** Check unit tests, typecheck, timing and live desktop and phone screenshots. [Evidence](../evidence/studio-harness-ui/THUMBNAILS.md).

## Boundaries

Single-tree harness only. The shared generator, renderer and other pages stay unchanged.

## Decision Context

[inferred] Use each preset's authored seed and age, and the saved recipe for My Trees. The browser core exposes structure and packed foliage without requesting a surface. One worker projects them orthographically and tests depth per pixel. The operator requested the follow-up on the existing unmerged Studio branch. Main Codex builds and reviews at high effort.
