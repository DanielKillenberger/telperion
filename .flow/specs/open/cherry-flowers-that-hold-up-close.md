---
id: cherry-flowers-that-hold-up-close
title: Cherry flowers that hold up close
after: [ue5-motion-vectors-autumn-shedding-flower-stalks-and-async]
---

# Cherry flowers that hold up close

## Goal

A cherry blossom cluster looks like a cherry blossom cluster from 30 cm, in the browser and in Unreal, and the blossoms no longer look loose from across the garden. Owner, 22 Dec 2026, on the Unreal close-up of the Sargent cherry: "The cherry flower stalk looks very strange and the flower also looks very strange. We have lots of artifacts in there."

## Findings (host, 22 Dec 2026, read in the code and values, not yet proven by a changed picture)

The shapes come from the core's flower and the species' values, so the browser builds the same ones. Pictures: `cherry_stalks_after_0p999.png` and `cherry_stalks2_after_0p999.png` in the Unreal builder's stills.

- **A wheel, not a cluster.** The Sargent values put 12 florets on a `rachis` of 0, so all start at one point, and `bloom.rs` gives every one the same `spread` (85 degrees) from the axis. They stand as spokes of a wheel. The code spreads them evenly round the axis and varies only their size.
- **Too big and too many, so petals cut through each other.** `petalLength` is 32 mm, a flower over 6 cm across at full size, on a 28 mm stalk. The wheel is about 175 mm round and 12 such flowers side by side need about 765 mm, more than four times the room. Nothing in the code keeps neighbours apart. The shards, dark slits and spikes are petals and stamens of one flower poking through the next.
- **The shipped Yoshino has the size fault too.** Its own header cites flowers 3 to 3.5 cm across, and its `petalLength` is 34 mm, a flower near 7 cm. Its comment says broad petals were chosen so that sprays overlap.
- **Petals are coarse.** `bloom.rs` builds each with 4 sections along and 2 across. With `petalCup` the two halves meet in a straight fold, and close up the petal looks like folded card.
- **Stalks borrow the stamen's width.** There is no stalk width of its own: `Ground::tube` and the drawn stalk use `stamenWidth`, 0.12 mm. The stalk is straight unless the flower bears fruit, has three sides, and has no green cup under the petals.

## Acceptance Criteria

- **R1** The stalk has its own thickness parameter, with a sourced value for both cherries. A stalk is visible in the 14 m view wherever it would cover enough of a pixel to be seen, by the same thin-wood treatment twigs get.
- **R2** Flower diameter, flowers per cluster and stalk length of Yoshino and Sargent cherry come from cited sources, and the drawn, opened flower measures within them.
- **R3** Flowers of one cluster stand at varied angles and lengths about the axis, by degree and from the seed, and hang as the species does. No cluster reads as a wheel in the close views.
- **R4** Petals of neighbouring flowers in one cluster do not visibly cut through each other in the close views. The share of crossing petals is counted before and after.
- **R5** A petal is a smooth curve at 30 cm with no fold down its middle. The far levels keep their triangle counts, and the cost of the near level is stated.
- **R6** With smaller flowers the tree still reads as a full bloom from 14 m. If the crown looks thin, the number of clusters on the shoots is the cause to work on, never oversized flowers.
- **R7** Before and after pictures at 30 cm, 1.5 m and 14 m in the browser and in Unreal, looked at by the host and shown to the owner before the pull request is called done.
- **R8** Other flowering presets are compared before and after. A change in one is either wanted and shown, or absent.

## Boundaries

- No species branch in generator or renderer: parameters only.
- The bare right side of the Sargent cherry at seed 7, age 26 is looked into under R6 and explained; the crown's growth is not changed here.
- Spurs with several clusters stay outside, unless R6 cannot be met without them; then stop and ask the host.

## Decision Context

- After the Unreal pull request, because both touch the stalk's drawing code (host).
- The film uses the Sargent cherry in close view, so this comes before the final shoot (host).

## Open Questions

- Whether 0.6.0 waits for this. Owner's call; the host recommends yes, because the shipped Yoshino cherry carries the same faults.
