---
id: a-distant-treetop-keeps-its-leader-separate-from-an
title: A distant treetop keeps its leader separate from an oversized group
---

## Goal

Keep the top of a distant tree at its grown height when fitting the leader and neighbouring wood together produces a stick wider than its chord.

## Acceptance Criteria

- R1 Reproduce the accepted mixed group on untreated willow seed 2 at age 40, then add a regression test. When an accepted mixed leader group has raw diameter strictly greater than its chord, separate the leader run and return both stable subsets to the existing fitting stack. Every stretch belongs exactly once, with one apex. Preserve ordinary accepted groups.
- R2 Compare clothed and bare willow and birch seeds 1–12 with the base across all steps. Retain unchanged outline, height, cover and leader checks. Report each changed step, including losses, triangle count, orientation and cost. No new invalid faces or failed seeds. Inspect matched distant views of the affected trees before acceptance.
- R3 Keep the generation and renderer guards, drawing gate, CI and independent Opus outcome QA. Record evidence under the spec ID.

## Boundaries

Wood simplification only. No growth, leaf seating, shader, thresholds, seed or species exceptions. Keep #626 separate. The ten-seed browser outline work remains open.

## Decision Context

31 Dec 2026. Independent scratch replay on master 15a71dce2 recorded in local ea72e0fa2 MASTER-ASPECT.md. Willow seed 2 accepted diameter 1.276 m against a 0.519 m chord. Separation improved willow from 8 to 11 passing seeds, birch stayed at 10. All 11 changed outputs improved height, eight worsened outline and five lost minimum cover. Confirm visual acceptability. Host chose Astra 6.3 for implementation throughput and Opus 5.6 for independent outcome assessment.

[CPU comparison and matched camera cases](../../evidence/a-distant-treetop-keeps-its-leader-separate-from-an/RESULT.md)

## Open Questions

Do the smaller outline and cover changes show in the matched views?
