---
id: a-view-builds-only-the-foliage-it-can-resolve
title: A view builds only the foliage it can resolve
after: [a-tree-keeps-its-group-widths]
---

## Goal

Reduce time and memory from seed to a walkable forest through selective construction in the existing pipeline.

## Acceptance Criteria

- R1 Check detail-on-request-study f4b775312 and trial 1a66f3fc6. Implement the smallest production slice that actually skips unresolved work. Instrument work omitted. No sampling from a full leaf list. Use the same growth, lineage keys and summary or children contract. Verify reconstruction against fully drawn trees on approach, in wind, winter and changing seasons. No per-species shortcut.
- R2 [inferred verification] Measure first useful view, nearest twenty, all 153, peak memory, upload, cold browser entry and frame time separately against matched baseline. Fail on visible regressions or slower steady frames. Test compact storage fidelity before relying on the 18 MB projection. Record what's still eager for wood and reproductive organs.

## Boundaries

Only this outcome. Keep old workers stopped and their worktrees untouched. Preserve the single botanical pipeline. No release or deployment by builders.

## Decision Context

Daniel approved the parallel launch plan 31 Dec 2026. Astra builds, Opus performs independent QA. No code review. Keep evidence under the spec ID. Host owns design and integration decisions.

## Open Questions

None before starting. Escalate product choices to host.
