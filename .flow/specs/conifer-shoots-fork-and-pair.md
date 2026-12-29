---
id: conifer-shoots-fork-and-pair
title: Scale and awl conifers bear forked shoots with paired scales
after: [scale-conifer-sprays, decussate-needle-sprays, the-card-is-taken-only-to-draw]
---

## Goal

A close look at a hinoki, a western red cedar, a sugi or a giant sequoia shows its real shoot: thin cords that fork again, flat or all round, clothed in small scales or awls with air between them.

## What is known

- The starts for these trees gave each leaf 24 to 48 leaflets, which drew feathers. With single leaves the engine's own conifer shoot appears (host's question of 29 Dec 2026; sweep in `CONIFER-SPRAYS.md`).
- The shoot's fan opens by `sprayFlatten` × `scaleAppress`, so an awl shoot that is not flat never forks.
- `oppositeLeaves` closes the fan by a factor `1 - oppositeLeaves` on both rows (43d8fac15, #296). It came with paired rosemary needles. While leaves were half paired, scales jumped between branches, and closing the fan hid it. It has no botanical reason: the scales of Chamaecyparis and Thuja are paired and their sprays fork.
- A shoot carries 100 to 144 leaves whatever their size, over branches 4.7 shoots long in sum. Scales of 4 mm reach 4 cm of a 14 cm shoot.
- No shipped tree has either row above zero. Of the pinned and stored ones only the Italian cypress does (`scaleAppress` 0.87, paired, not flat): it is a bare cord today and will fork.

## The law

With a = `scaleAppress`, f = `sprayFlatten`, o = `oppositeLeaves`, l = the leaf's length:

1. **Forking follows a alone.** Leaves that hug their shoot leave the light to it, so the shoot divides where a needled one lengthens. It opens by degree from a = 0 and is fully open from about a = 0.25, the least of the awl trees (sugi 0.27).
2. **f says in which plane.** At 1 every branch leaves in the shoot's own plane, as today; at 0 they leave round it, each a golden angle on; between, by degree. A branch's own forks do the same about it.
3. **Leaves sit on a branch as on the shoot**, in that branch's frame: the needle law, the closing by a, and pairs a quarter turn on by o. A pair is always given to one branch whole, so nothing jumps while o rises, and the factor goes.
4. **Their number follows from length over length:** the length of all branches ÷ (0.34 l), the overlap the code keeps today. No cap. A branch too short for about six leaves does not open, so a monkey puzzle's 35 mm leaves leave its shoot whole.
5. **The branches differ** in place, angle and length by fixed draws, no longer in mirrored pairs.

At a = 0 every term is today's, so Norway spruce, Scots pine, dawn redwood, coast redwood and every broad-leaved tree stay the same to the byte.

## Cost by arithmetic

Whole shoot of 14 cm, branches 0.66 m in sum:

| Leaf | Leaves per shoot, today | after | Triangles near, about |
|---|---|---|---|
| hinoki 3 mm | 100 to 144 | 650 | 10,000 |
| red cedar 4 mm | 100 to 144 | 480 | 8,000 |
| sequoia 6 mm | 100 to 144 | 320 | 5,000 |
| sugi 10 mm | 100 to 144 | 190 | 3,000 |

A tree has one such mesh, shared by all its shoots, so memory hardly moves. Only the nearest shoots draw it. The clusters keep about 48 leaves, widened to the same area; the spikes (64) and the card (6 triangles) keep their counts.

## Acceptance Criteria

- **R1** A paired, flat scale shoot forks as an unpaired one does; the rise of `oppositeLeaves` moves no leaf by a jump.
- **R2** An awl shoot with `sprayFlatten` 0 forks round its axis.
- **R3** The number of leaves on a forked shoot follows branch length over leaf length.
- **R4** Shoots with `scaleAppress` 0 are the same to the byte.
- **R5** Far levels keep the shoot's cover: the area of the clusters and the silhouette of the card within the bounds the present tests hold.
- **R6** Close pictures of the four species stand beside their photographs, and the triangles near and far and the frame time of a grown hinoki are measured before and after.

## Boundaries

- One mesh per tree: all shoots of a tree share their pattern, turned, tilted and sized one by one as today. A pattern of its own per shoot would need several meshes per tree and a change to the renderer.
- Blunt scales are an existing row: `tipSharpness` begins at 0.02, and 0 was refused for that.
