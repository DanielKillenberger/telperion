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
- **R4:** `[inferred]` A fork below the floor also stays on a primary
  that is itself above the floor. The same drop thinned those crowns.
- **R5:** `[inferred]` Bloom seats are the same set at every floor as
  before the change.

## Boundaries

The change is the fork drop in `twigs.rs` and the density test. Presets,
the packer, tolerances and the collapse of long primaries stay as they
are. No species branch and no cap. The branch stays local and unpushed.

## Decision Context

**Cause.** A primary whose reach is under one 36 cm step keeps both
internodes below the floor. Its forks were still dropped by
`floor > sr0`, and nothing carried their sprays. At a 5 cm reach each
fork is at least 10 cm long against a primary of at most 6 cm, so the
forks held 94% to 98% of the sprays.

**Fix.** A fork now leaves only with the joint that seats it. The drop
is deleted, so a retained primary builds the same twig as full detail.
Every fork on a short primary is under 28 cm and was already one
straight step, so each costs one node.
[Measurements](../evidence/short-forked-spruce-coarse-density/RESULT.md)
show equal counts at every floor for reaches from 5 to 35.9 cm.

**Rejected: weight on the primary.** The packer's `len_ramp` gives no
capacity to an edge shorter than 95% of a shootlet, so a 25 mm primary
edge cannot hold the fork's sprays at any weight.

**Rejected: straightening a two-step fork.** Above-floor primaries carry
forks of 28 cm or more as two internodes. One merged edge would pass
`len_ramp` where neither internode does and add sprays the full tree
lacks. These forks keep both steps. Production requests only floors 0
and 14 mm, where every long primary already collapses.

**R4 changes shipped presets between the two production floors.** At
1.5 mm the age-25 preset spruce goes from 9,266 to 11,325 sprays against
11,193 at full detail, on 13,675 nodes instead of 9,294.

**Not covered: long primaries off the preset.** A primary of 36 cm or
more still collapses to one edge with the weight formula of
`spruce-refinement-and-wasm-refusal`. At the 14 mm floor and age 25 it
draws 43% of the full count at reach 0.36 with forks 0.94, and 144% with
no forks. The preset's own reach stays inside 25%. This predates the
change and needs a design decision; the evidence file states a proposal.

## Friction

13 Dec 2026: the contact helper compared every spray with every chord
and took 70 s for one 23,343-spray tree, against a 120 s test budget.
It now buckets chords by 25 cm cell; the twelve-case test runs in 12 s.
Fixed in this change.

## Review

Flow-Review lines follow each round.

## Digest

`[inferred]` R4 keeps below-floor forks on above-floor primaries; R5
keeps bloom seats unchanged.

A fork is dropped only together with its joint, so a short primary's
coarse twig equals its full twig.

| | |
|---|---|
| R1 | density, prefix: 5 cm reach, forks 0 and 0.94, ages 8/25/50 |
| R2 | contact under 0.5 mm at both floors |
| R3 | full detail and shipped 14 mm output unchanged |
| In | fork drop in `twigs.rs`, density test |
| Out | packer, presets, long-primary collapse |

No open questions for this spec. The long-primary finding goes to the
host as a recommendation.
