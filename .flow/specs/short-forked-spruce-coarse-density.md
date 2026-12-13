---
id: short-forked-spruce-coarse-density
title: Keep the crown of a short, forked spruce at reduced wood detail
after: [spruce-refinement-and-wasm-refusal]
---

## Goal

A conifer with a short twig reach must keep its crown when the forest
draws it at the 14 mm wood floor. Review `s-523` found (S1) that Norway
spruce with only `twig_reach_m = 0.05` changed drew 53 of 3,071 sprays
at age 8, while `source_prefix` still reported a full crown.

## Acceptance Criteria

- **R1:** For Norway spruce seed 101 with `twig_reach_m = 0.05`, at fork
  probability 0 and at the preset's 0.94, ages 8, 25 and 50: the count
  implied by a 0.3 prefix at the 14 mm floor is within 25% of the full
  count and within 0.01 spray of the unthinned coarse count.
- **R2:** In the same twelve cases every spray base touches emitted wood
  within 0.5 mm, at floors 0 and 14 mm.
- **R3:** `Detail::FULL` and every shipped preset at the 14 mm floor stay
  byte for byte. All existing assertions and tolerances stay as written,
  including `retaining_short_internodes_does_not_enable_coarse_blooms`.
- **R4:** Withdrawn in review round 1. It kept below-floor forks on long
  primaries too, which changed shipped presets at in-between floors.
- **R5:** `[inferred]` Bloom seats are the same set at every floor as
  before the change.
- **R6:** Every shipped preset stays byte for byte at in-between floors
  as well, checked at 1.5 mm.

## Boundaries

The change is the fork drop in `twigs.rs` and the density test. Presets,
the packer, tolerances and everything a long primary does at any floor
stay as they are. No species branch and no cap. The branch stays local
and unpushed.

## Decision Context

**Cause.** A primary whose reach is under one 36 cm step keeps both
internodes below the floor. Its forks were still dropped by
`floor > sr0`, and nothing carried their sprays. At a 5 cm reach each
fork is at least 10 cm long against a primary of at most 6 cm, so the
forks held 94% to 98% of the sprays.

**Fix.** A short primary keeps its forks with its joints, on the same
36 cm switch that already keeps the joints. Its twig is then the full
twig at every floor. Each of its forks is under 28 cm and was already
one straight step, so each costs one node.
[Measurements](../evidence/short-forked-spruce-coarse-density/RESULT.md)
show equal counts at every floor for reaches from 5 to 35.9 cm.

**Rejected: weight on the primary.** The packer's `len_ramp` gives no
capacity to an edge shorter than 95% of a shootlet, so a 25 mm primary
edge cannot hold the fork's sprays at any weight.

**Withdrawn: keeping every below-floor fork.** The first fix deleted the
drop for long primaries as well. Review round 1 (S1) held it against the
request to preserve all shipped presets: at 1.5 mm it moved the age-25
preset spruce from 9,266 to 11,325 sprays and from 9,294 to 13,675
nodes. Long primaries now behave exactly as before.

**Not covered: long primaries.** Two ranges stay outside 25% and predate
this change. Both need a design decision; the evidence file states the
numbers and a proposal.

- Collapsed below the floor, away from the preset's reach: at 14 mm and
  age 25 a 36 cm reach draws 43% of the full count with forks 0.94 and
  144% with none.
- Above the floor with forks below it: at 1.5 mm the preset spruce draws
  61% of the full count at age 8 and 83% at age 25.

## Friction

13 Dec 2026: the contact helper compared every spray with every chord
and took 70 s for one 23,343-spray tree, against a 120 s test budget.
It now buckets chords by 25 cm cell; the twelve-case test runs in 12 s.
Fixed in this change.

13 Dec 2026: another session's training jobs held up to 8.3 GB of the
10 GB GPU from 13:20. The gate's device tests failed on `Out of Memory`
or `Parent device is lost` in four runs, about 55 minutes of waiting.
One test, `concurrent_request`, still fails with the card idle and also
on `3cc8b1823`; the evidence file has the runs. A local machine
condition; reported to the host, not specced.

## Review

Round 1 found S1, fixed in `d99f7d680` by narrowing the change to short
primaries. The reviewer's sandbox is read-only, so the review was static.

Flow-Review: c5ee338d25909392054c56983ebdb45bb98b0681 NEEDS_WORK round=1 by=openai/gpt-6.3-astra family=other lenses=1/1 declined=-

Round 2 resolved S1 and found nothing new.

Flow-Review: dc32ac28769e8fd161aa30692e483e6259b23de9 SHIP round=2 by=openai/gpt-6.3-astra family=other lenses=1/1 declined=-

## Digest

`[inferred]` R5 keeps bloom seats unchanged.

A short primary keeps the forks on its retained joints, so its coarse
twig equals its full twig.

| | |
|---|---|
| R1 | density, prefix: 5 cm reach, forks 0 and 0.94, ages 8/25/50 |
| R2 | contact under 0.5 mm at both floors |
| R3, R6 | full detail and shipped presets unchanged at every floor |
| In | fork drop on short primaries in `twigs.rs`, density test |
| Out | packer, presets, long primaries |

No open questions for this spec. The two long-primary findings go to the
host as a recommendation.
