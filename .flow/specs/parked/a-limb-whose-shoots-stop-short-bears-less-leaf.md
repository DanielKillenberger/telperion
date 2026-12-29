---
id: a-limb-whose-shoots-stop-short-bears-less-leaf
title: A limb whose shoots stop short bears less leaf
---

## Goal

A plant whose shoots stay short carries less leaf, as a stunted plant does. Today a limb keeps its whole leaf area however short its twigs are, and packs it on them as more and smaller leaves or needle clusters.

Who asked: found while building thorns (29 Dec 2026); the host left it out of that change.

## Background

- Measured on the shipped Norway spruce at 20 years: 41,388 needle clusters as shipped. With `shootHardening` 1 it draws 160,254 at a `thornLength` of 2.5 cm, 675,197 at 1 cm and 2,353,515 at 5 mm. With `twigReachM` 0.05 and no thorns it draws 296,941.
- Cause, read in `foliage_pack/limb.rs`: a cluster longer than the twig it stands on is held back in size, and the limb takes more clusters until its leaf area is drawn.
- A blackthorn-like shrub gains up to 24 % more leaves for the same reason.
- Unknown: how leaf area falls with shoot length on real plants. A source is needed before a law is written. Also unknown: whether the leaf should be missing only in the drawing or already in the year's growth, where it feeds the wood.

## Acceptance Criteria

- **R1** The leaf area a limb bears falls by degree as its shoots stop shorter, by a law with a cited source.
- **R2** The spruce above, hardened all the way or with twigs of 5 cm, draws no more clusters than as shipped.
- **R3** A plant whose shoots reach their usual length is the same to the byte as before.
- **R4** Crown density at reduced detail still matches full detail.

## Boundaries

- No cap on the number of leaves and no refusal.
- No new parameter unless the source shows species differ in it.

## Decision Context

- 29 Dec 2026, host: parked. None of the eleven thorny species is a conifer, so nothing for 1.0 waits on it.
