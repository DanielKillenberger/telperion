# Old limbs hang by their load

One law (`bend_year`, `grow/sag.rs`): what a year adds to a limb's load bends the wood that is there to bear it, and the bend stays. The new ring pulls with `reactionStrain` and turns the piece back towards the pitch it was laid at, or upright for a stem, and never past it. A cut springs the wood back at once. It replaces the relaxing creep, the shade opening, `limbLift` and `limbSettleYears`.

`reactionStrain` is 1,840 microstrain, from Thibaut and Gril 2021 (Peer Community Journal 1:e46, table 2: tension wood 2,427 less opposite wood 587, 36 trunks of 30 species). Its pull grows with the lean up to 30 degrees and no further (Yamashita et al. 2007, Annals of Botany 99:487, abstract only). Not taken: a value of the trunk's own, and a fitted 2,000.

## Measured, 27 Dec 2026

The tables were measured before the review's fixes to the law (a ring never overshoots, a crown to one side bends an upright stem, a cut springs back). Those moved the mean heights at 40 years by 1 % at most, and beech and birch at 80 years keep their widths within 0.1 m.

Height / width in m at 80 years, mean of 16 seeds, common landing `c8cefa956` to this branch:

| Species | Before | Now | | Species | Before | Now |
|---|---|---|---|---|---|---|
| Norway spruce | 30.1 / 11.9 | 30.7 / 12.5 | | Japanese maple | 6.5 / 8.8 | 7.6 / 9.7 |
| Scots pine | 13.1 / 10.0 | 13.1 / 9.3 | | Weeping willow | 13.2 / 10.9 | 15.2 / 13.2 |
| Silver birch | 28.4 / 16.8 | 28.9 / 9.9 | | Yoshino cherry | 9.1 / 9.0 | 10.1 / 9.1 |
| Oregon white oak | 14.5 / 15.9 | 16.4 / 16.6 | | Laurelin | 11.1 / 10.8 | 12.2 / 10.3 |
| European beech | 14.9 / 11.3 | 14.4 / 7.6 | | Telperion | 11.3 / 10.8 | 12.4 / 10.5 |

Trunks leaning past their limit, of 64 seeds, and the worst in % of the height: maple 4 (19.7) to 2 (19.6), oak 1 (22.4) to 0 (14.7), beech 0 (10.1) to 0 (4.9). The trunk is the first axis while it is half as thick as at its foot. The maple's thin top arches further than it did: 12.4 % at the mean over the whole first axis, from 7.5.

## The width of beech and birch

The beech's limbs are as long as before (6.3 m along the ten longest, from 6.1) and leave the trunk at the same pitch (48 degrees, from 44), but their outer halves stand at 58 degrees, from 5. `shootOrthotropy` (0.04) turns every new shoot towards the sky, and the old yearly creep pulled the limb down again whatever it carried; its light limbs now stay where they grew. Mean of 12 seeds at 80 years:

| Trial | Height | Width | Outer half |
|---|---|---|---|
| Before the law | 15.4 | 11.2 | 5 degrees |
| As is | 14.9 | 7.7 | 58 |
| `shootOrthotropy` 0.02 | 15.1 | 8.9 | 49 |
| `shootOrthotropy` 0 | 15.5 | 10.1 | 36 |
| `shootOrthotropy` 0, `lateralAngleTarget` 0.4 | 15.8 | 11.0 | 30 |
| `limbMoeShare` 0.28, no source for it | 15.0 | 10.1 | 37 |

No light, tropism, creep or strain row does as much.

The birch is narrow for the same reason (`shootOrthotropy` 0.06). It was 16.8 m wide before the law, at the mean of 16 seeds; of 12 seeds at 80 years:

| Trial | Height | Width | Outer half |
|---|---|---|---|
| As is | 29.1 | 10.3 | 62 degrees |
| `lateralAngleTarget` 0.4 | 29.4 | 12.7 | 59 |
| `shootOrthotropy` 0 | 29.3 | 16.0 | 37 |
| `shootOrthotropy` 0.03, `lateralAngleTarget` 0.4 | 29.4 | 15.9 | 42 |
| both 0 and 0.4 | 29.4 | 18.5 | 9 |

None of these is shipped; they were measured, not looked at. Spruce (0.2) and pine (0.17) carry the same row and kept their width.

## Known limits

- On a tree whose top was cut, the limbs below swing up and their twigs turn with them, by up to 90 degrees over ten years (the test's bar).
- A twig on a shoot within a few degrees of plumb may turn by up to about 120 degrees round it in one year.
- A crown of leaves on a thin young stem bends it to the ground: an oak grower with 20 leaf clusters or more on every shoot tip (`rosetteLeafCap`) loses its standing leader on 4 of 60 trees, and with 100 on 28. The law takes a shoot to be as thick as its wood, not as `primaryRadiusM` says. With that radius in the bending the tree with 100 stands (8.6 m at 19 years, from 1.5), and the shipped species come out up to 5 % lower at 40 years. No shipped species needs it; the date palm stands as before.
- On swollen, strongly focused trunks a ring folds past its neighbour on 23 of 60 trees, from 12, mostly by a millimetre or two; on amphora trunks on none, from 3.
- A far spruce of 30 years takes a third more triangles (247 from 186 at the mean of 12) for a fifth more leaf area.

## Waiting for the fitted rows

- `every_step_of_a_young_birch_keeps_its_shape`: 22 of 48 past a bar, 12 before.
- `wood_geometry_footprint_stays_bounded_across_all_six_species`: its caps are sizes of one tree a species. The shipped maple is up to 9 % over, the spruce up to 6 %, the control willow and spruce up to 5 %.
- The digests of grown trees and the generated parameter docs.
- Growing time: a birch of 40 years read 45 ms, from 30, on a busy machine. Not repeated on a quiet one.
