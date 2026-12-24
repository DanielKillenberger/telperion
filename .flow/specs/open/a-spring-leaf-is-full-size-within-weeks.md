---
id: a-spring-leaf-is-full-size-within-weeks
title: A spring leaf is full size within weeks
---

## Goal

A leaf that opens in spring reaches its full size in the time its species takes, a few weeks for most trees. Today every deciduous species keeps growing its leaves until midsummer, so a tree drawn in April or May carries leaves that are too small and a crown that is too thin.

Found by the species builder on 24 Dec 2026 with witch hazel, drawn on 23 April beside a photograph of that day: the real shrub is covered in leaves, ours was nearly bare, and bud break had to be moved to mid-February to come near.

## What is known, and how

Read on master 860790de6, `crates/telperion-core/src/pipeline/grow/convert.rs`, `SeasonPose::annual`: a leaf's scale runs from 0.18 to 1 on `ramp(p.budburst, 0.5)`, so the end is midsummer for every species, whatever its bud break. The same function's `leaf_keep` ends 0.10 of a year after bud break and `shoot_elong` 0.14 after it. No parameter moves any of these ends. The leaves of a rosette take another course, with an expansion time of its own (`pipeline/foliage/crown.rs`, `unfolded`).

Unknown: which published times fit which species; whether a drawn April tree is thin only because of the leaf's size, or also because `leaf_keep` still holds leaves back.

## Acceptance Criteria

- **R1:** One parameter gives the time from bud break to full leaf, as a share of the year, by degree. Its default and bounds rest on a cited source for temperate broadleaves.
- **R2:** Tests: at bud break plus that time the leaf has its full size, whatever the bud break; before it the size rises without a jump; at midsummer and at every whole age nothing changes, to the byte.
- **R3:** Whether shoots and the number of open leaves should end with the same time is settled from the source, and the choice is written down. If they do, the two fixed numbers 0.10 and 0.14 go.
- **R4:** Pictures, large, before and after: witch hazel on 23 April beside its photograph, with its true bud break; oak and Japanese maple in mid May; the year played in the Studio from March to June without a jump.
- **R5:** The Yoshino cherry is shown in bloom by default. Its shipped view is compared before and after; if a difference can be seen, it goes to the owner before the merge.
- **R6:** Studio, three.js, Unreal and still pictures follow the same course, and the generated documents are renewed.

## Boundaries

- No species branch and no calendar date in the code.
- Autumn stays as it is.

## Decision Context

- 24 Dec 2026, host: a wrong bud-break date in a species, to make up for this, is not accepted; the witch hazel goes back to its true date.
- 24 Dec 2026, host: a developmental time, not a target size at a date.

## Open Questions

None.
