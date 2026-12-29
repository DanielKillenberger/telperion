---
id: a-cut-oak-grown-again-keeps-its-short-stubs
title: A cut oak grown again keeps its short stubs
---

## Goal

An oak (seed 14, 30 years, cut at 0.35 of its height) loses a 28 mm stub when the cut tree is grown again. A stub that stood after the saw stands after a reload.

## Acceptance Criteria

- **R1** The oak of seed 14 keeps the stub; the test is red on master.
- **R2** A sweep of oaks, birches and spruces cut at several heights loses no stub of 5 mm or more on being grown again.

## Boundaries

- Cuts already saved keep opening.

## Decision Context

- Seen on master c0f3929ff, which has the grazed-limb fix, 29 Dec 2026.

## Open Questions

- The cause is unknown.
