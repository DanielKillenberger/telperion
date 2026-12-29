---
id: side-buds-open-by-degree
title: How readily a conifer shoot's side buds open is a parameter
after: [conifer-shoots-fork-and-pair]
---

## Goal

A sugi seen from 1 m is separate ropes of awls with air between them, a red cedar is flat hanging fans, and both with leaves of their real size.

## What is known

Every shoot of pressed scales or awls opens the same 21 side branches (`conifer-shoots-fork-and-pair`). Fitting four species by hand to photographs (29 Dec 2026) showed that everything else about the shoot follows from existing rows: the thickness of the cords, flat fans, blunt tips, how they hang. Fewer branches could be had only by drawing longer scales, 5 to 6 mm where a hinoki's are 2 to 3, because a branch without room for its scales stays a bud. The sugi could not be had at all: with awls of 14 mm it stayed a closed mat.

What is missing is a cause: how many of its side buds a shoot opens.

## The law

`/canopy/sideBudBreak`, s, from 0 to 1, default 1, wire 527. It is the share of the shoot's side buds that open.

1. **Each bud waits for a share of its own**, w. For the nine buds on the shoot itself w = 0.5 (1 - a), where a is how far along the shoot the bud stands. For the twelve on its branches w = 0.5 + 0.25 ((1 - a) + (1 - a of the branch it stands on)). So the shoot's own buds open before those on its branches, and among both the ones near the tip first, as buds do.
2. **It opens by degree:** smoothstep from w to w + 0.25, over 1.25 s. At s = 1 every bud is wholly open and at s = 0 none is. The branch's length and the size of its leaves follow, as they already do for a branch short of room.
3. **The leaves of a closed bud are gone**; the shoot's others keep their places. As before, a forked shoot bears no fewer leaves than it had unforked, so where few buds open and the leaves are long they stand closer on the branches there are.
4. **The middle level of detail draws the same leaves throughout.** It draws one leaf for several, and counts them as if every bud were open, so none is swapped for another as buds open.
5. With all buds closed the shoot is one cord clothed in its leaves, not the unforked shoot of old.

It acts only on a shoot that forks: leaves pressed to it (`scaleAppress` above 0) and short enough for a branch.

## Acceptance Criteria

- **R1** From 0 to 1 no branch, leaf or shoot jumps, the first state is a single cord and the last is today's shoot: `side_buds_open_by_degree_from_a_single_cord`; in the middle level of detail `no_cluster_changes_place_at_once_as_the_side_buds_open`.
- **R2** The buds nearest the tip, and those on the shoot itself, open first: `the_buds_near_the_tip_and_on_the_shoot_itself_open_first`.
- **R3** At 1 every shoot is today's to the byte: the nine shipped presets and a coast redwood of the series by hash, and a hinoki, red cedar, sugi and giant sequoia too.
- **R4** The row changes a tree or says why it is dormant there: `every_canopy_row_changes_a_grown_tree_or_says_why_not`. A tree saved before opens with it at 1.
- **R5** Pictures at 1 m and 5 m of the four species with leaves of their real size stand beside photographs; the sugi's ropes are separate at 1 m; the red cedar's nearest shoot is well under the 15,968 triangles of the hand fit.

## Boundaries

- The sparse level, sixteen spikes for shoots a few pixels long, picks its sixteen anew whenever a shoot's leaves change in number, by this row as by any other. That stays (host's worker, 29 Dec 2026).
- The crowns of the four trees are not fitted here, nor their limbs' bare ends; both follow as their own work (host, 29 Dec 2026).
- Vigour is not read: a shoot already opens fewer branches where it is short, because its scales find no room.

## Decision Context

- The host asked for a propensity and not a count, with today's behaviour as the default, opening by degree, the tip first (29 Dec 2026).
- Fitted by eye beside photographs, with real leaf sizes: hinoki 1 (scales 3 mm), red cedar 0.4 (4 mm), giant sequoia 0.35 (6 mm), sugi 0.15 (awls 10 by 2 mm, round in section and curved inward). The hinoki needs no closed buds: with fewer its fronds turn stringy.
- With few buds open a shoot has less leaf area, so the canopy sets more shoots for the same foliage. That is the canopy's law, not this one's: a hinoki of ten years goes from 4,615 to 9,663 shoots as the row goes from 1 to 0.4.
