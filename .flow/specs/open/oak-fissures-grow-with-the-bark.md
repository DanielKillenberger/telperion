---
id: oak-fissures-grow-with-the-bark
title: Oak fissures grow with the bark
after: [a-trunk-s-bark-never-folds-over-itself-at-a-bend]
---

## Goal

Test whether growth-driven cracking can deliver the bark fidelity Daniel wants at real-time cost.

## Acceptance Criteria

- R1 Use the right side of https://x.com/cybrdelic/status/2138377556868857992 as a visual reference only. Compare oak against two real photos and current material at 0.3, 0.9 and 2.5 m in two lights and in motion. First try existing rows. Test girth-driven splitting, stress release and weathering through existing layers and shared bake only where needed.
- R2 [inferred verification] Preserve plane and redwood bark. No scanned textures, new species branches, per-tree texture sets or per-frame solver. Measure generation, memory and GPU delta at 1440p. Escalate over 5 percent or perceptible regression. Keep experimental code out of production until proven.

## Boundaries

Only this outcome. Keep old workers stopped and their worktrees untouched. Preserve the single botanical pipeline. No release or deployment by builders.

## Decision Context

Daniel approved the parallel launch plan 31 Dec 2026. Astra builds, Opus performs independent QA. No code review. Keep evidence under the spec ID. Host owns design and integration decisions.

## Open Questions

The host ended this experiment series on 31 Dec 2026. The spec remains
open because no tested treatment met the visual goal. Any future work
should revisit how the primary fissure network forms and breaks. The
host ruled out further tuning of groove width in this series.

## Experiment

[Initial material trials](../../evidence/oak-fissures-grow-with-the-bark/RESULT.md)
compare the preset with ten overrides. The shared bake and production
presets remain unchanged. The host approved a disposable static approximation.
The same report records its two seeds, motion, wrap checks and 1440p timings.
The host reviewed the sheets. CPU timing remained inconclusive.

The host rejected orientation and unloading. A second disposable test
isolated primary spacing and shoulder profile in the original preset.
[Four-way results](../../evidence/oak-fissures-grow-with-the-bark/RESULT.md#primary-spacing-and-shoulder-profile)
show narrower channels but persistent closed plates. No variant shipped.

The host rejected fixed spacing and shoulder changes. The
[local split comparison](../../evidence/oak-fissures-grow-with-the-bark/RESULT.md#local-split-comparison)
shows the same shared relief scaled by girth at ages 12 and 40. Individual
incisions are visible up close. Crack development over time remains unproven.

On 31 Dec 2026 the host rejected static extra splits after inspecting all
four girth sheets at 0810a94d8. Retain them as controls. A disposable
[CPU strain probe](../../evidence/oak-fissures-grow-with-the-bark/RESULT.md#girth-and-crack-extension-on-a-cpu-patch)
used six measured radii. Seven of 30 plate interiors divided but the broad
closed outlines persisted. Existing sampling cannot replay the sequence
from one fixed height field. This is a proxy, with no claim of growth
history. The experiment stops before any architecture or production change.

On 31 Dec 2026 the host rejected the additive strain overlay because it
retained the original boundaries. The independent
[primary boundary ablation](../../evidence/oak-fissures-grow-with-the-bark/RESULT.md#primary-cell-boundary-ablation)
isolates the inflated faces. A directional replacement fits the existing
bake format and retains coarse variation, but raises the mean height and
leaves broad trenches. The recommendation is to keep it out of production.

On 31 Dec 2026 Opus 5.6 returned **BLOCKED** at
`5ce9eca51f2aee99d18e26892bb77d3aeca249a0`. The host rejected every
material tested through that head. The host clarified that mature Oregon
white oak also has closed blocks. Judge block shape against quga27, broken
seams against quga505 and relief and edge detail against the right half of
the private bark reference. A closed outline by itself is no defect.

A separate [variable-width fissure test](../../evidence/oak-fissures-grow-with-the-bark/RESULT.md#narrow-fissures-on-the-primary-network)
removed the shoulder and restored a narrow groove on the original network.
The packed height mean stayed near stock, but coarse variation fell by
25% at mip 4. After inspecting both sheets at 184c03b35, the host rejected
the variable groove for its smooth continuous rims and that loss of
coarse relief. Keep the shipped material unchanged. Draft #622 preserves
the evidence only.
