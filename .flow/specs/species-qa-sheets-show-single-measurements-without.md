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

31 Dec 2026. The pilot uses equal endpoints for both observations and
bounds. The host chose to preserve least() and recognise “up to”, “>”,
“can surpass” and “more than” directly attached to the supported measure.
Keep ambiguous cases neutral with the supplied context. See the
[pilot comparison and checks](../evidence/species-qa-sheets-show-single-measurements-without/RESULT.md).

31 Dec 2026. Opus QA blocked 6a860f8f6 on quiver tree and argan.
The host requested compound dimensions and direct less-than bounds.
The replay also found the equivalent “<” on Norfolk Island pine. The
formatter uses the existing measurement grammar and checks only the
attached measure.

## Outcome QA

31 Dec 2026. Independent Opus 5.6 outcome QA passed at
`b82fafc936f40d964b18886a6f5fccda43498365`, clearing the prior blocker.
The host confirmed R1 and R2 are met, ran all 25 tests successfully and
reproduced both the quiver tree and argan fixes. Each cache set contained
240 equal-endpoint facts across 191 species. Rain tree “up 30 m”,
flowering dogwood “About 20 feet or wider” and mopane “sometimes more”
remain neutral with their original context. The change affects reporting
only and has no drawing or runtime effects.

## Friction

31 Dec 2026. The shell guard rejected a dynamic evidence output path.
Using literal paths resolved this locally in under a minute. No repository
change is needed for the guard.
