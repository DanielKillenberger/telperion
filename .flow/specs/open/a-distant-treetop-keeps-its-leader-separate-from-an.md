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

31 Dec 2026. Independent scratch replay on master 15a71dce2 recorded in local ea72e0fa2 MASTER-ASPECT.md. Willow seed 2 accepted diameter 1.276 m against a 0.519 m chord. Separation improved willow from 8 to 11 passing seeds, birch stayed at 10. All 11 changed outputs improved height, eight worsened outline and five lost minimum cover. The host chose Astra 6.3 for implementation and Opus 5.6 for independent outcome QA.

## Outcome

The host inspected the [outline sheet](../../evidence/a-distant-treetop-keeps-its-leader-separate-from-an/outline.jpg) and [cover sheet](../../evidence/a-distant-treetop-keeps-its-leader-separate-from-an/cover.jpg) on 31 Dec 2026. Small edge changes are visible, including the rightward lean of willow 2's tip at 135°. The host accepted them for more consistent leader height. Outline accuracy varied by angle.

- R1 passed. The regression failed on the original fitter and passed after separation. Every input stretch was accounted for once and the apex stayed on the same run.
- R2 passed. All 11 changed steps improved geometric height error. Of 88 rendered views, 67 improved, 15 tied and six lost one pixel of height accuracy. All finished within one pixel of full detail. The [results](../../evidence/a-distant-treetop-keeps-its-leader-separate-from-an/RESULT.md) include every changed step, costs and losses.
- R3 passed both guards, the full drawing gate and Opus 5.6 outcome QA at `f0be89fdaaf13a86b21fdce94d513e3bd3e51404`. GitHub Tests and fresh outcome QA on the final head are pending.

## Friction

The host reviewed all eight reports on 31 Dec 2026.

- Use literal log names for the test wrapper and camera server. Dynamic paths triggered shell safety checks. Source the preparation script so it inherits the wrapper's raw directory.
- The existing throughput audit covers cold core and renderer dependency builds. Keep each checkout's target private. For repeated core test builds, use the short core-test route from #633 where available and batch diagnostics per build.
- Classify numeric comparisons in the generation inventory with the code change. The guard caught both missing classifications.
- Match the original curve and foliage inputs in the CPU and rendered comparisons. Switching to winter changed the bare willow from 414 to 396 triangles and required two extra scratch builds.
- Check GPU process types before launch. Eleven idle desktop clients appeared on the compute list and were distinct from active compute jobs.
