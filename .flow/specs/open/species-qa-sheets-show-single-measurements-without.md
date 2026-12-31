---
id: species-qa-sheets-show-single-measurements-without
title: Species QA sheets show single measurements without inventing an upper bound
after: [qa-brings-a-species-as-close-as-its-parameters-reach]
---

## Goal

Keep the source meaning when a species reference supplies a single measurement.

## Acceptance Criteria

- R1 Reproduce the 25 cm aspen case in scripts/tree-check/bundle.py. When both supported endpoints are equal, show one neutral measurement with the existing context. Preserve true upper and lower bounds, ranges, unit conversion and source filtering. Check the full fact formatter as well as size.
- R2 Add focused regression tests and compare the affected pilot lines on the available cached source sheets. Report any ambiguous changes and record independent Opus QA.

## Boundaries

Reporting only. No changes to the judge’s criteria, existing verdicts, generator, raw sources, library or services. No new renders.

## Decision Context

31 Dec 2026. Follow-up to qa-brings-a-species-as-close-as-its-parameters-reach. Host reproduced equal low and high of 0.25 yielding “up to 25 cm” on master. #624 evidence 26742a761 records the typical mature diameter. Astra 6.3 implements this focused fix and Opus 5.6 checks the outcome. No code review.

## Open Questions

Check whether any source encodes an explicit bound with equal endpoints before deciding how to preserve it.
