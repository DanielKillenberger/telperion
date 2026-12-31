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

The [measurements and reproduction](../evidence/growing-the-creek-spruces-takes-less-time/RESULT.md) and [CPU driver](../evidence/growing-the-creek-spruces-takes-less-time/RESULT.md#cpu-driver) cover R1 and R2. Four paired native runs with independently grown trees saved 1.13% of spruce CPU time and 1.22% of stand elapsed time at the median. All 153 carried trees matched the baseline twice. The grower still bends each year because the geometry and loads change. No foliage packing or renderer edits.

## Friction

The host read and disposed of all four reports on 31 Dec 2026.

1. Finding the planting and rebuilding the driver took two minutes. The result now includes the reusable source. Rebuilding the renderer took another minute. Keep the real planting inputs so a frozen list cannot drift.
2. The host reserved separate CPU and GPU timing windows during the 01:37–01:41 CET wait. The builder prepared the side-frame changes and proof.
3. The 01:45–01:48 CET GPU window kept CPU work paused after the paired trials. The builder recorded results during that wait.
4. Cold compilation took over 2½ minutes alongside five other Cargo jobs. The host staggers cold builds and keeps a separate target directory per checkout.
