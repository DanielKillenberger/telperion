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
- **Four new `/bloom` rows** (builder, 22 Dec 2026): `lateralFlowering` (side buds of young wood flower by degree), `pedicelWidth`, `pedicelVariation` and `spreadVariation`. The first and the last two default to 0, where nothing changes. `lateralFlowering` is the route for R6, because a cherry's terminal bud is a leaf bud. The host approved the route and its share of 0.15, the lowest that reads as full bloom at 14 m.
- **R5's far levels changed, approved by the host** (22 Dec 2026): "R5's aim was cost, and they keep 26 triangles far away with a closer shape." The whole ladder is cut from one petal sheet: 26, 36, 58, 188 and 698 triangles for a flower of five petals, where it was 26, 172 and 242. The host saw it at 26, 78, 248 and 698; a repeated timing then showed the half-distance view at twice master's cost, and the three middle levels were recut to stand as near the petal with fewer triangles.
- **A petal is a sheet of its own** (`bloom/petal.rs`), no longer the leaf blade with a cleft cut into it. A notched petal is blunt, with one narrow notch. The first version had a kink on each side of the notch and read as ten petals; the host saw it.
- **Petals keep apart inside a cluster only.** `bloom/umbel.rs` leans the stalks of one cluster apart until their open rims clear. Flowers of different clusters still cross, about one petal in ten, where shoots cross.
- **In the browser a thin stalk is widened to a pixel** by the twigs' own rule (`ribbon.wgsl`), so R1 adds no second treatment. In Unreal neither twigs nor stalks get one: the plugin draws both at their true width and the engine's temporal anti-aliasing averages them. Widening the stalks alone would draw a 1 mm stalk heavier than the twig that bears it. Review round 1 called this a blocker for R1; it is declined for that reason, and the host agreed (22 Dec 2026): "in Unreal stalks and twigs are treated alike". Drawing both as the browser does is a follow-up. **At 14 m no single stalk can be made out**, in Unreal or in the browser: 1 mm is about a sixteenth of a pixel there. In Unreal a crown without stalks is only a little lighter, and in the browser it differs even less. A stamen is left out of a level once it would cover under an eighth of a pixel.
- **A stalk is as thick at any length** `pedicelVariation` gives it, and thinner only while its bud is still opening. The organ's one byte for a stalk holds its length, so the drawing reads the thickness from it: whole from a tenth of the longest on.
- **The calyx is part of the stalk**, three stalks wide under the petals. Fused flowers get it too, which is why a test's rosemary changes.
- **A family saved before `pedicelWidth`** is given its stamens' width in Studio, the width its stalk was drawn at.
- **The Wasm ceiling holds.** Master left 4,886 bytes under it and this change took 5,773. Three vector helpers are one copy each on wasm now.
- **Re-pinned:** the catalogue digests for the new rows, and the flower hashes of Yoshino, Telperion and Laurelin in `retire_bit_identity.rs`. Their curve, wood and leaf hashes did not move; their bounds did, to hold the new flowers.
- **Stalk colour and anthers are follow-ups** (host, 22 Dec 2026), not part of this change.
- **Two render tests fail on master too**, `petal_white` and `thinning`, with the same numbers on this desk's card. They are among the five of #311, CI skips them, and this change leaves them alone.

## Open Questions

- Whether 0.6.0 waits for this. Owner's call; the host recommends yes, because the shipped Yoshino cherry carries the same faults.
