# What rounds a beech's top

30 Dec 2026. A paper, no code. "Ours" is the beech of #580: its crown closes, but it stands as a cone.

**Finding.** A beech's top is round mainly because two or three equal leaders share it, not because one leader slows down. About half of all beeches are forked; almost no spruce is. Our grower cannot make a second leader: when a trunk forks, the new half is booked as a side branch. That is the restriction to take away, and it needs no new row.

## The curve to follow

Crown radius over its widest, by height in the tree. Median of each group.

| | .975 | .925 | .825 | .725 | .625 | .525 | widest / height |
|---|---|---|---|---|---|---|---|
| scans, half open, 16 to 20 m (5) | .42 | .55 | .74 | .89 | .88 | .89 | .29 |
| scans, half open, 20 to 25 m (4) | .44 | .62 | .86 | .93 | .96 | .97 | .34 |
| scans, forest, up to 30 m (8) | .52 | .74 | .94 | .94 | .81 | .51 | .17 |
| scans, forest, 30 to 34 m (7) | .48 | .70 | .84 | .91 | .88 | .88 | .16 |
| scans, forest, over 34 m (12) | .58 | .78 | .96 | .93 | .84 | .47 | .15 |
| ours, forest, year 100, 26 m | .18 | .26 | .44 | .63 | .78 | .97 | |

The smallest trees are nearly as round as the oldest, so rounding does not wait for age. No scan is below 16 m, and the half-open trees have no known age.

## Does the top round by itself when the leader slows? Not enough

**In the grower.** `heightScale` from 161 down to 60, 40 and 30 slowed the leader and left the radius at .925 between .19 and .24. Side axes slow with it: a side shoot's yearly limit is .26 of the leader's at year 10 and .27 at year 99. The same ageing and the same carbon hit both.

**On paper.** One leader on a height curve to 40 m, limbs born at its tip. Each limb grows `1 - λ·V^((1-λ)/λ)` of the leader's own step, where λ is `apicalControl` (.69 here) and V the leader's growth over its best.

| radius at .975 / .925 / .825 | 17 m | 31 m | 36 m |
|---|---|---|---|
| hold for life, as #580 | .10 .21 .41 | .11 .20 .41 | .10 .20 .40 |
| hold let go as the leader slows | .11 .23 .44 | .21 .38 .71 | .26 .49 .86 |
| the same, and limbs keep their own pace | .15 .27 .48 | .98 1.0 1.0 | 1.0 1.0 1.0 |
| scans of about that height | .42 .55 .74 | .48 .70 .84 | .58 .78 .96 |

Letting go does about half the work in an old tree and almost nothing in a young one. Limbs with a pace of their own overtake the leader.

## What does round it: forks

**The scans.** In 18 forest beeches a median of 2.5 axes carry the top tenth (1.1 to 4.9). At .6 of the height it is still one. They part at .61 of the height and stand about 8° off upright. More axes go with a rounder top (r = .53) and a wider crown (r = .70). Ours has exactly one axis in every tree.

**A survey.** GenTree scored mature trees for forks into equally thick, equally long stems. Counted from its open table:

| | trees | forked | by height quarter, shortest to tallest |
|---|---|---|---|
| sessile oak | 392 | 68 % | .76 .68 .64 .62 |
| beech | 494 | 54 % | .59 .59 .46 .53 |
| Scots pine | 505 | 21 % | .32 .19 .24 .11 |
| Norway spruce | 423 | 5 % | .06 .05 .07 .02 |
| silver fir | 325 | 4 % | .01 .02 .06 .06 |

Four in five beech forks sit in the middle or upper third. Taller beeches are not forked more often, so forking does not wait for a tired leader either.

**On paper.** Two leaders that part at .61 and lean 8°, each with #580's cone, give .36 .41 .51 at 31 m. With the hold let go as well they give .52 .65 .89, close to the scans. At 17 m both together give .29 .38 .54, still short.

## What stops our low limbs

One thing taken away at a time, forest, year 99, median of three seeds. Limbs whose tips stand between .35 and .6 of the height, distance from the trunk.

| taken away | median, m | longest tenth, m | tree, m |
|---|---|---|---|
| nothing | 2.9 | 4.0 | 26.5 |
| **my row, `sideAxisReach` .31 to 1** | **9.2** | 10.6 | **18.3** |
| neighbours | 4.2 | 5.5 | 27.5 |
| neighbours half as close | 3.6 | 4.5 | 26.3 |
| half the side buds | 4.1 | 5.6 | 34.3 |
| bending and wander | 3.2 | 4.1 | 26.3 |
| `apicalControl` to .05 | 3.0 | 3.7 | 25.2 |
| height limit, `heightScale` 200 | 2.9 | 3.9 | 26.6 |
| ageing | 2.9 | 3.6 | 23.7 |

It is my row; nothing else comes near. Shedding was read from the trace, not switched off: every one of these tips pays for itself. Without the row the tree is 8 m shorter, because trunk and limbs share one purse of carbon. That is the second restriction. In a closed wood a scanned crown is only about 5 m in radius, so 4 m is nearly right there. The 9 m belong to beeches with room.

## Two candidates

**A. A fork makes two leaders. My choice.** `sympodialAbort` already forks a trunk. `propose.rs` then gives the new half `order + 1` and none of the trunk's standing (`meta_reiter` 0), so it is held back like any side branch. Let it take over its parent's standing by degree, by its share of the fork. The grower already has that state, `reit`, used today for stems from the base.

- Rows: none added. `crownArrest`, which forces a fork at a set height, may become needless. Six of the 12 shipped presets use it. To be shown, not promised.
- Spruce: `sympodialAbort` is 0, so nothing changes and the top stays pointed.
- Oak (.48): its forks become real leaders, as in two of three surveyed oaks. I expect it broader and more upright, perhaps too upright.
- Ten of the 12 shipped presets fork and may move. Each needs the eye.

**B. The hold follows the leader.** The formula above replaces `sideAxisReach`, and could replace `apicalRelax` and `apicalRelaxHeightM`. No row is added.

- It is the only one that lengthens low limbs. On paper, with room: 5.2 to 7.3 m at 31 m, 6.0 to 9.5 m at 36 m.
- Spruce: the top stays pointed (.14 .26 .48 at 31 m with today's `apicalControl` of .76), but the crown gets half as wide again. At .9 it stays narrow.
- Oak (.3): nearly free from the start, a broad round crown (.29 .45 .69).
- Danger: freed limbs take from the leader's purse, which slows it, which frees them more. With the row at 1 the tree already stops at 18 m.

**Why A first.** It works in young and old trees, B only in old ones. It parts beech and oak from spruce as the survey does. It corrects a wrong booking instead of adding a law. B comes second, on top of A, if a beech with room still has short low limbs.

**#580's row** is tried both ways under A. If two leaders close the crown without it, it goes. If not, B is what should replace it.

## How A is judged

Picture first, at the first good candidate, in the forest and alone. Then six seeds:

- 2 to 3 axes at .75 of the height, one at .6;
- a radius of at least .40 at .975;
- at least 26 m tall in the forest at year 100.

It fails if the tree falls below 24 m or the lone beech loses its dome. Lost height is the likeliest failure: `sympodialAbort` at .3 already costs 4 m today.

## Weak points

- The paper model shares no carbon between axes, so it cannot foresee lost height.
- Four scans have hardly more than one axis at .75, and their radius at .925 is still .62. Ours is .26. Forks below that height are not the whole story.
- Not even both candidates together reach the young trees' curve.
- The lean of 8° comes from medians of 18 trees. The survey scored forks by eye and avoided damaged trees. Frost and damage also make forks; the grower only draws them by chance.
- The height curve is assumed. The scanned trees carry about 105 rings at breast height at 31 m; the curve needs 87 years.

## Sources

- In full: [Barthélémy and Caraglio 2007](https://pmc.ncbi.nlm.nih.gov/articles/PMC2802949/). Repeating the tree's own plan inside its crown is a common step in building a crown.
- Methods, and the table itself: [GenTree, Opgenoorth and others 2021](https://pmc.ncbi.nlm.nih.gov/articles/PMC7970660/), CC0. Trees without a score, and 24 pines scored 0, are left out.
- Abstract only: Wilson 2000, "Apical control of branch growth and angle in woody plants". A branch freed from its leader can grow more and may bend up. That supports B, which here rests on arithmetic.
- Refused to be read: Wilson in full, beech yield tables, and the [study of frost and forks in beech](https://www.afs-journal.org/10.1051/forest:2006091/pdf).
