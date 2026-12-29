---
id: a-palm-flowers-and-fruits-among-its-fronds
title: A palm flowers and fruits among its fronds
---

## Goal

A palm bears its flowers and fruit as real palms do: in branched clusters that grow from the axils of its fronds and hang or stand among or below them. Nine species of the series wait for this one part.

Who asked: the owner wants 200 species in 1.0 (29 Dec 2026); the host chose this part first because it frees the most species.

The nine: Canary Island date palm, coconut, queen palm, Cuban royal palm, California and Mexican fan palm, Bismarck palm, Mediterranean dwarf fan palm, traveller's palm.

## Background

- Since #358 a flower stalk forks into smaller stalks. Whether that organ can stand in a frond's axil was not checked before the build. It can: an old bud on wood already carries that organ at a seat of its own, and a frond's axil is such a seat.
- Whether anything in the grower forbids flowers on a stem that bears fronds was not checked either. Nothing forbids them, but nothing makes them: a palm has no leafy shoots, so none of the three places a flower could stand in (shoot tips, leaf axils, old buds) exists on it. Probed on 9cb5ea5da: a palm with every flowering row raised carries no flower.

## Acceptance Criteria

- **R1** A cluster grows from the axil of a frond, at the age and in the months the parameters give, and stays there as the crown moves on, so that on a palm with a crownshaft it ends up below the fronds. No count of clusters is set by hand; the number follows from fronds, age and a propensity.
- **R2** The stalk forks, bends under the weight of its fruit and carries flowers, then fruit, by the engine's existing law for ripening.
- **R3** Coconut, a date palm and a fan palm each grow with it from parameters alone and are shown beside photographs, with sources for length, stalk orders and fruit size.
- **R4** Every shipped tree that has no such cluster is the same to the byte. Seeds of one palm differ in their clusters.
- **R5** Studio, three.js and Unreal draw it by the paths they have for flowers and fruit; near and far, and in a cut tree.
- **R6** `dist/telperion.wasm` stays under its 2,000,000 bytes.

## Boundaries

- No branch on species. No new sort of organ if the forking stalk can be let into the axil.
- The palm species themselves are made in the series, not here.

## Decision Context

- **The seat is the only new part** (host, 29 Dec 2026). A frond's axil hands the existing cluster a seat, a heading and the time it opens. The chance is `/bloom/flowering` times `/bloom/axillaryShare`; no new row says how many.
- **`/bloom/axilDelay`** (host). How old a frond is when its axil may flower, as a share of a frond's life. It may pass 1: the cluster then hangs below the living fronds.
- **`/bloom/peduncle`** (host). The bare share of any cluster's axis. At 0 every tree is as it was.
- **`/bloom/rachis` to 5 m and `/bloom/pedicel` to 2 m** (host), read at the source: RESULT.md of this spec.
- **A cluster's axis bends as a beam of its own thickness** (build). Under the old law any load hung it plumb, inside the trunk. It keeps the bend of the most it has carried, so an emptied stalk does not spring up. Only a cluster with both a `rachis` and fruit feels it; no shipped tree has both.
- **Nuts on an unforked axis press each other aside** (build), by the contact open petals already have. Fruit of a forked cluster is not solved for contact.
- **In a drawn cut a cluster goes with its seat** (build), however low its fruit hangs, so none stays in the air.
- **The crownshaft stays out** (host). A royal palm's clusters come to hang below its fronds, but the green sheath they stand under is missing. Whether that is built is the host's later decision.
- **Unreal shows the flowers and not the fruit**, as on every tree there today: the C interface hands over no growth or ripeness of a fruit. Its material also holds a flower's opening to 1, so on a palm that flowers all year some clusters flower in the wrong month there. Left to a spec of its own (build, put to the host 29 Dec 2026).
- **A cluster's date is the age drawn** (build). A growing tree is grown on to the end of its year, so a request hands over the age it draws; the season a caller asks for says only how far the flowers are.
- **A season as long as the year never closes** (build). Only then may a cluster open after the spread of openings and flower on past the year's end. Any shorter window ends on its day.
- **A frond's stalk is green by its rows** (host). It is wood and wears `/material/bark*` below `/material/matureRadius`, the trunk's colours above it. A dead frond's stalk stays green, since no row turns it.
- **The tree maker's readings of the shipped trees are not taken again here** (host, 29 Dec 2026). They still fit their starts, but none knows the two new rows, so the solver leaves those alone. The twig builder changes every start too; they are taken once for both.
- **Grow-in playback steps its clusters once a year** (build). It holds the season still so that nothing flickers, and shows the clusters of the year's end throughout that year.
