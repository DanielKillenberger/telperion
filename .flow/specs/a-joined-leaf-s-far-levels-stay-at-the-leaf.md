---
id: a-joined-leaf-s-far-levels-stay-at-the-leaf
title: A joined leaf's far levels stay at the leaf
---

## Goal

A leaf whose leaflets are joined (`leafletJoin` above 0) reaches no farther from afar than it does from close by, and each of its levels says truly how far it strays.

Who asked: the host, 30 Dec 2026, from the builder's finding while looking for the cause of a far level that stood 1.85 m out on a leaf of 0.19 m.

## Background, measured on 30 Dec 2026

- The farthest levels draw a joined leaf as flat sectors. A sector's outer edge ran parallel to its line at the fork, and its width was the area left over divided by the sector's height. Where a sector leans, that height goes towards nothing and the edge becomes metres long.
- A level's stated deviation measured how far the leaf stands from the level, never how far the level's own corners stand from the leaf.
- A later step (`cover::keep`) moves a level's corners out until it hides as much sky as the finest. It takes the middle of each row across a blade, and a joined leaf is one blade, so its corners moved out from the middle of the whole leaf. The stated deviation was left as it was.
- On 400 random leaves of joined leaflets 0.1 m long, 1,003 levels strayed, counted as built and as drawn.

## Acceptance Criteria

- **R1** No corner of any level stands farther off the finest level than that level states, over 400 random joined leaves and for the Chinese windmill palm, each as built and as drawn.
- **R2** No level states more than twice the leaf's own reach.
- **R3** The windmill palm is shown before and after at distances where its levels change, with triangles and frame time.

## Boundaries

- The rule that a level keeps its stated distance when its corners are moved stays for every other leaf: it was chosen so.
- No leaf without a join changes.

## Decision Context

**Built, 30 Dec 2026.**
- A sector's outer edge stands square to its way out and is as wide as covers the rest. For a sector that does not lean this is the edge it had.
- A level states at least how far its own corners stand off the finest, as built (`joined/levels.rs`) and again after its corners were moved (`cover.rs`, `reached`).
- Each part is needed: with the square edge alone 191 levels still stated too little, and with the honest deviation alone single leaves had far levels more than 2 m wide.

**After the first review and GitHub's run, 30 Dec 2026.**
- Leaflets that lie over one another were counted once each in a sector's area. The outer edge is now no wider than the sector's leaflets span. Of 600 random leaves the widest far level stated 2.6 times the leaf's reach, and now 0.8; the farthest level hid up to 64 % too much sky, and now at most 2 %. R2 holds with the leaf's own reach as its bound, also for 40, 100 and 256 broad leaflets all round. The palm's levels do not change by it.
- The measurement after the corners were moved ran on every shoot with a core too, whose rings repeat a coordinate as joined leaflets do. It now asks the family's own join. A test draws such a shoot from where it was.
- It also stops at a corner as soon as that cannot be the farthest.

| MacBook M3 Max | Before (44c6746b8) | As first reviewed | Now |
|---|---|---|---|
| `every_canopy_row_changes...` | 15.9 s | 113.1 s | 16.1 s |
| `pinna_partition_roots...` | 0.4 s | 24.1 s | 0.4 s |
| `round4_continuity...` | 3.6 s | 55.8 s | 3.6 s |
| The palm's leaf, built once a tree | 19.6 ms | 29.5 ms | 23.9 ms |
| A scale conifer's shoot, its levels, once a tree | 8.0 ms | 8.6 ms | 8.5 ms |

The conifer's last half millisecond repeats, though nothing is measured there any more. Its cause was not looked for.

**R3, the windmill palm** (4.4 m high, 41 leaves), on a screen 1080 pixels high, MacBook M3 Max. Difference is from the picture with every leaf at its finest, a pixel, of 255.

| Distance | Leaf triangles before | after | Frame before | after | Difference before | after |
|---|---|---|---|---|---|---|
| 90 m | 14,628 | 15,088 | 2.07 ms | 2.07 ms | 1.02 | 1.01 |
| 150 m | 5,658 | 15,088 | 1.97 ms | 1.98 to 2.04 ms | 0.67 | 0.39 |
| 300 m | 5,658 | 5,658 | 1.82 ms | 1.83 to 1.85 ms | 0.16 | 0.15 |
| 600 m | 1,374 | 1,407 | 1.58 to 1.66 ms | 1.58 to 1.59 ms | 0.037 | 0.037 |

At 150 m the palm had lost its fans and showed light specks; now it looks like the finest. Of the 23 shipped presets and starts, no other leaf's levels change.

**Known weak spots.**
- The corners of a joined leaf still move out from the middle of the whole leaf. Moving each sector's from its own middle might let the 138-triangle level be used nearer; it was not tried.
- Frame times are of whole frames by the clock, since the card's own timer gives negative times on this Mac.
