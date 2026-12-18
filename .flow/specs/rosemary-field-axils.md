---
id: rosemary-field-axils
title: Rosemary field axils
after: [rosemary-leap-integration]
---

## Goal

Keep flower locations identical when requesting a field with or without drawn leaves.

## Acceptance Criteria

- R1. The combined seed 1 recipe returns identical flower counts in every cell on a 32³ grid.
- R2. Field-only builds without active axillary sites still skip coverage.

## Boundaries

No changes to the drawn tree or to builds without geometry.

## Decision Context

The parent requested integrating all five drafts together. This same-branch review follow-up fixes S1. On 3ba6ce5a0 the two requests disagreed in 156 cells because a field alone skipped the tuft adjustment. Share the existing active axil check between coverage and placement. See the [integration results](../evidence/rosemary-leap-integration/RESULT.md).

## Digest

The same active axil request now runs the same coverage pass. No new parameters.
