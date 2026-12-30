---
id: shorter-colliders-where-two-boughs-pass-close-by
title: Shorter colliders where two boughs pass close by
after: [a-sawn-bough-is-parted-where-it-was-cut]
---

## Goal

When a cut makes two pieces of two boughs that pass close by each other, the pieces do not push apart.

A collider is a straight capsule with a radius that covers the bend of its limb. Where two boughs pass close by, their capsules can reach into each other although the wood does not. Within one body this does nothing. Once a cut makes two bodies of them, a game's solver pushes them apart.

## What was measured on 30 Dec 2026

19 trees, each sawn level at 23 heights: Oregon white oak of 60 years, seeds 1 to 7; European beech and silver birch of 40 years, seeds 1 to 6. A pair counts where colliders of two bodies reach into each other by more than 5 mm.

| Limbs of the pair | Before | Now |
|---|---|---|
| Clear of each other in the wood | 9 pairs in 14 cuts, worst 24 mm | none |
| Grown through each other | 43 pairs in 99 cuts, worst 76 mm | 38 pairs in 89 cuts, worst 72 mm |
| One bears the other | 2 pairs in 2 cuts, worst 53 mm | the same |

No pair got worse. Each third stump was sawn again at 0.6 of its height: there too no two limbs meet that are clear in the wood.

Over all 437 cuts stump and piece have 160,281 colliders, 160,177 before.

**What a game body can carry.** The Unreal plugin gives a body 64 capsules at most, the thickest first. The metres of wood these cover, where there are more to choose from, the mean of such bodies:

| Body | Before | Now |
|---|---|---|
| Oak, stump | 10.30 | 10.30 |
| Oak, piece | 15.90 | 15.90 |
| Beech, stump | 12.05 | 12.05 |
| Beech, piece | 21.19 | 21.19 |
| Birch, stump | 20.24 | 20.24 |
| Birch, piece | 27.17 | 27.17 |

The worst single body, a piece of oak seed 6, loses 0.6 %.

**Time.** On a busy machine it takes 1.7 to 2.2 ms of a cut of 240 to 900 ms on the oak of 60 years, the best of 25 runs, and 11 to 17 ms of 2.3 to 3.7 s on one of 150 years.

**A correction.** The pair that led here, limbs 46 and 1243 of the oak of seed 7, does not pass 3 mm apart. The thin limb runs right through the thick one: their wood overlaps by 35 mm, and 48 of 1,056 corners of its bark lie inside. The 3 mm were measured from ring to ring, and the rings stand 10 cm apart. No collider cures wood that is in wood. That pair is now evidence in `a-shoot-does-not-grow-through-its-tree-s-older-wood`.

## How it works

At a cut, each collider of one body is asked against those of the others the same cut made: the stump, and every stem of the piece. Where two meet and shorter ones would not, both are halved, and halved again, until they are clear. A half can stand out where the whole did not, so each new one is asked again. Two that cannot be clear are halved until they reach no deeper than they did.

The shortest piece runs from one ring of its limb to the next. The wood is straight in between, so nothing shorter follows it closer. Two that still meet at that size stay whole. In nearly every case their wood meets too. A piece that ends at a cut keeps the width of the whole collider, so beside one a pair may be left whose wood is clear by up to about a centimetre; the survey has none.

A collider that ends at a cut was pulled in by its radius, so that its round reaches the cut. The piece that keeps this end is the same collider made shorter, with its line and its width. So it reaches the cut as before, covers what it covered, and stands out nowhere the whole one did not. A stem of thin wood still takes its colliders by the width they were fitted with, not by the piece's.

All other colliders stay as they were fitted.

## Acceptance Criteria

- **R1** Over the trees above, no cut pushes two limbs apart by more than 5 mm whose wood is clear of each other (host).
- **R2** No pair that forks or crosses gets worse than before (host).
- **R3** Every collider still covers all the wood it stands for, and a tree nobody cut keeps the colliders it had.
- **R4** The metres of wood under Unreal's 64 colliders stay within 1 % of before, on stumps and on pieces, by the table above. The core knows nothing of that number (host).
- **R5** It takes under 10 ms of a cut on the 60-year oak (host).
- **R6** It holds for a second cut on a stump too (host).

## Boundaries

- No change to a tree's wood, leaves or cut faces.
- Limbs that grow through each other are the growth's to cure, not the colliders'.

## Decision Context

- Host, 30 Dec 2026: left out of `a-sawn-bough-is-parted-where-it-was-cut` as a known limit, and parked here. Built the same day: the numbers above show it helps limbs that are clear of each other.
- Host, 30 Dec 2026: only colliders of two bodies are halved. The first version halved them on the whole tree before the cut: 12.5 % more colliders, and under Unreal's 64 a beech stump lost 21 % of its covered wood.

## Open

- Unreal's plugin widens every collider to 15 mm. With that, five pairs that are clear in the wood still reach into each other by 5 to 10 mm in seven of the 437 cuts; before it were ten pairs in 15 cuts, by up to 24 mm. Two of the five got deeper by it, from 3 to 9 mm on a beech and from 7 to 10 mm on an oak. On a stump sawn again the worst is 12 mm. That least radius is the plugin's own and older; the bar here is asked of the colliders the core hands out. Host, 30 Dec 2026: written down, no change now.
