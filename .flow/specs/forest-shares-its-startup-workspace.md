---
id: forest-shares-its-startup-workspace
title: The forest shares its startup workspace
---

## Goal

Reduce temporary graphics memory in the public landscape while keeping its
growing trees, lighting and settled pictures unchanged.

## Acceptance Criteria

- R1. Run ordered wood jobs through one segment workspace. After it grows,
  the groups waiting through a turn draw the same settled picture as a
  freshly prepared stand at that pose.
- R2. Reserve the distinct bark and leaf surfaces of the announced stand
  before uploading trees. Keep later arrivals possible and use one pair of
  scratch maps per ordered batch of bark bakes.
- R3. Present the browser forest without copying depth to a spare canvas
  attachment. Preserve the depth of public drawing targets and overlays,
  and compare settled colours with the original renderer.

## Boundaries

No change to the public scene, growth, camera, level selection, sample count
or wood output sizes. No new response to an undersized wood output.

## Decision Context

The host requested this independent split on 30 December 2026. The last
wood job can ask for the largest workspace, so bind it at dispatch after
all jobs have been prepared. Reserve by bark inputs and potential leaf
surfaces. The raw blade alone misses compound leaves. The same plan can
share space across seeds and ages, and different plans can reserve more
than the final layer count. Assignment uses the grown leaf in every case.

[Checks](../evidence/forest-shares-its-startup-workspace/RESULT.md)
