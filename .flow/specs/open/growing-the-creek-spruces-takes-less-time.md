---
id: growing-the-creek-spruces-takes-less-time
title: Growing the creek spruces takes less time
---

## Goal

Reduce the time spent growing trees before a visitor can walk.

## Acceptance Criteria

- R1 Reprofile the 74 spruces in the 153-tree planting. Trial study GROWING.md attributes 45 of 51 growth CPU seconds to them. Start with repeated wood solves during shoot selection and bending. Delete repeated work where inputs agree. Keep all growth years, contacts, seed variation and one grower. No caps.
- R2 [inferred verification] Run matched interleaved trials with spread and repeatability, cross-species controls and whole-stand impact. Prefer equal bytes. Any change needs measured gain, botanical and geometry proof, and no visible regression. Coordinate engine edits with selective foliage work.

## Boundaries

Only this outcome. Keep old workers stopped and their worktrees untouched. Preserve the single botanical pipeline. No release or deployment by builders.

## Decision Context

Daniel approved the parallel launch plan 31 Dec 2026. Astra builds, Opus performs independent QA. No code review. Keep evidence under the spec ID. Host owns design and integration decisions.

## Open Questions

None before starting. Escalate product choices to host.

## Evidence

The [measurements and reproduction](../evidence/growing-the-creek-spruces-takes-less-time/RESULT.md) and [CPU driver](../evidence/growing-the-creek-spruces-takes-less-time/creek.rs) cover R1 and R2. Four paired runs saved 1.13% of spruce CPU time and 1.22% of stand elapsed time at the median. All 153 carried trees matched the baseline twice. The grower still bends each year because the geometry and loads change. No foliage packing or renderer edits.

## Friction

[Builder log](../evidence/growing-the-creek-spruces-takes-less-time/FRICTION.md). The matching driver is retained here. The host scheduled separate measurement windows. A core-only driver with frozen planting inputs and staggering cold builds remain suggestions for the host.
