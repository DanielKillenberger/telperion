# A tree slows down before it stops growing: what was measured

30 Dec 2026, on `dd7f66232`, rustc 1.98.1, profile `ci`. "Before" is that commit, "now" the same with this change. Every tree is grown from its seed. Heights are in metres.

## Height growth ends by degrees

Seed 1. The first seven and the birch, oak and beech are fitted rows, some of them drafts that are not shipped yet.

| | 40 y before | now | 80 y before | now | 120 y before | now | 160 y before | now |
|---|---|---|---|---|---|---|---|---|
| Giant sequoia | 23.3 | 22.3 | 46.6 | 36.3 | 55.6 | 41.1 | 55.6 | 42.1 |
| Western red cedar | 21.1 | 19.7 | 41.9 | 32.2 | 42.1 | 37.2 | 42.1 | 39.9 |
| Sugi | 16.1 | 16.1 | 36.4 | 29.2 | 40.5 | 34.7 | 40.5 | 37.6 |
| Coast redwood | 21.6 | 21.6 | 46.4 | 40.8 | 59.5 | 51.7 | 60.0 | 59.1 |
| Norway spruce | 15.5 | 15.5 | 28.8 | 28.8 | 40.3 | 39.5 | 46.5 | 43.7 |
| Scots pine | 8.7 | 8.7 | 15.8 | 15.8 | 26.6 | 23.5 | 38.1 | 28.5 |
| Common hawthorn | 7.5 | 7.5 | 10.6 | 10.5 | 13.5 | 12.1 | 15.0 | 12.9 |
| Silver birch | 12.0 | 12.0 | 21.4 | 21.4 | 34.4 | 27.7 | | |
| Oregon white oak | 9.8 | 9.8 | 15.1 | 15.1 | 19.4 | 19.3 | | |
| European beech | 10.9 | 10.9 | 15.0 | 15.0 | 15.0 | 15.0 | 15.1 | 15.0 |
| Date palm | 17.0 | 17.0 | 27.3 | 27.3 | 32.8 | 32.8 | 35.0 | 35.0 |

- Steepest fall from one five years' growth to the next, as a share of the best five years, on four seeds: birch 0.51 to 1.00 before, 0.21 to 0.33 now; sequoia 0.27 to 0.41, now 0.13 to 0.19; cedar 0.36 to 0.52, now 0.12 to 0.17.
- To 30 years ten of the eleven keep their height to a thousandth. The hawthorn, whose shoots are short of surplus from 16 years on, is 1 % taller at 10 years, the same at 20 and 4 % taller at 30.
- Birch, spruce and pine, ten seeds each, have the same height to a millimetre in every one of their first 20 years with the ceiling and without it. One pine earns 1.93 times its cost in one year, but its carbon gives it a third of its full length, less than its surplus allows.
- Most a limb stands above the leader, four seeds each: Scots pine 0.6 before and now; cedar 2.0 before, 0.2 now; sequoia 1.0 before, 0.1 now; birch 0.1 both.

## One bad summer

The whole tree earns six tenths in one year. Metres behind the same tree without it.

| | after 5 y before | now | after 40 y before | now | living ends that year, before | now |
|---|---|---|---|---|---|---|
| Sequoia at 60 | 3.35 | 0.30 | 18.42 | 0.10 | 2963 to 918 | 2793 to 2533 |
| Oak at 60 | 0.89 | 0.18 | 4.86 | 0.54 | 230 to 2 | 244 to 216 |
| Birch at 60 | 0.3 | 0.0 | 6.8 | 0.1 | 39 % left | 76 % left |
| Spruce at 60 | 0.13 | 0.39 | 0 | 0.21 | 2985 to 1440 | 3293 to 2556 |

The spruce pays 0.39 m, 1.2 years of its growth, where before it paid 0.13: before, the ends that died left their carbon to the leader. Of 24 oaks at 40 years, 23 are less than a year behind after five; the worst is 1.7 years (before: 3 of 24, the worst 6.7).

## A loss that lasts

The review found that a tip at a loss could live on: the wood it ends, which may do better than the tip, renewed its leaves. Now a tip at a loss renews by its own balance and opens no new shoot. Once it is given up, its wood renews by the wood's balance again, as before. In `a_loss_that_lasts_ends_the_tip` 238 birch tips are held at half the wood's part of their cost while their wood earns double. 24 are left after five years and none after eleven.

That changes little in a whole tree, for few tips stay between the two costs for long. A tip that earns a little more than it costs is another matter: it is not at a loss, it keeps its leaves and can stand for decades without growing. The top of a birch at 120 years has not grown for 18 years on one seed and 33 on another.

## Shade

A tree of the same kind is put 3 m away at 40 years, and the old limb pieces left on that side are counted. Oak and spruce, three seeds each: within 3 % of before to 70 years. Beech, 24 seeds: 19 differ by 6 pieces or fewer at 70 years, of about 77 a tree. Two keep one limb more that was given up at 41 years before, of 28 and 116 pieces; it bears its leaves for the 30 years that were looked at. They alone make the sum of all 24 larger, by 7.4 %; the other 22 have 8 pieces fewer between them. In the open, wood pieces and leaf area are within 1 % of before to 80 years on these three.

Resting is not what keeps those two limbs. Each rule was switched off by itself on the 24 beeches, 8 oaks and 8 spruces. With the resting off from the year the neighbour comes, all beeches and oaks and six spruces keep the same pieces at 70 years; two spruces have one piece fewer. The two beeches were slightly different trees by then, one through the ceiling and one through the resting of its first 40 years, each with a limb just strong enough to stay. With both rules off all 40 trees are the ones before this change, to the piece.

In `a_shaded_limb_goes_as_soon_with_its_tips_resting` the limbs that die are the same, year by year, whether their tips rest or not.

## Every shipped tree at its shipped age

20 of 23 stay within 3 % in height, spread and leaves drawn, 19 of them within 1.3 %. Three do not, and their rows need reading again:

| | Height | Spread | Leaves drawn |
|---|---|---|---|
| Red frangipani, 25 y | 3.30 to 2.98 (-10 %) | 2.63 to 2.37 (-10 %) | 3,960 to 6,000 (+52 %) |
| American witch hazel, 18 y | 3.88 to 3.44 (-11 %) | 1.53 to 1.39 (-9 %) | 588 to 323 (-45 %) |
| Common hawthorn, 25 y | 5.98 to 6.00 (0 %) | 7.44 to 6.80 (-9 %) | 215,350 to 226,525 (+5 %) |

The witch hazel is shown in autumn, with few leaves left. The next largest is the teak (-2.1 %).

**The frangipani's rosettes.** The first form of this change left it with half its leaves. An end kept its rosette by its vigour times the length of its last shoot, and shoots are shorter now. The ends had not died, so the length was the wrong measure, and it went. The means of 24 seeds at 25 years, with the fewest and the most:

| | Before | First form | Now |
|---|---|---|---|
| Height | 3.58 m | 3.05 m | 3.05 m |
| Spread | 2.72 m | 2.46 m | 2.52 m |
| Ends with a rosette | 151 (124 to 176) | 81 (62 to 113) | 231 (166 to 358) |
| Leaves | 3,619 | 1,951 | 5,540 |

The rows of the tall conifers were fitted to the old wall and need reading again as well: sequoia, cedar, sugi, redwood, and the pine past 100 years.

![Before and now, side by side](before-and-now.jpg)

From the top, always before and then now: Scots pine at 160 years, birch, sequoia and cedar at 120, seeds 2, 3 and 4, the whole tree and its top; below them the frangipani, the witch hazel and the hawthorn. The frangipani's crown is fuller than before, the witch hazel looks the same, and the hawthorn has another shape.

## Four tests of today were red, two still are

All four pass on `dd7f66232`. Two of them judge the mean or the spread of a few trees, and the owner moved their bars on 30 Dec 2026: maple 6.0 to 5.0, acacia 0.25 to 0.20. Both pass now. The other two judge one named tree and are still red. The table has the bars as they were.

| Test | What it finds | The same question asked of more |
|---|---|---|
| `across_seed_diversity...` | Heights of 16 Japanese maples vary by 5.7 %, bar 6.0 | Over 64 trees 5.9 % before, 5.7 % now. Before, two of four blocks of 16 kept the bar: 6.0, 5.5, 6.1, 5.3. Now none: 5.7, 5.1, 5.8, 5.4 |
| `crown_arrest_walk...` | The top of an arrested acacia is flatter than that of one left to grow by 0.22, bar 0.25, the mean of 8 trees | Over 24 trees 0.224 before, 0.208 now. Before, one of three blocks of 8 kept the bar: 0.26, 0.20, 0.22. Now none: 0.22, 0.20, 0.21 |
| `stems_start_beside_each_other...` | Two boughs of an oak cut at 6.7 m overlap by 21 mm, bar 5 | The same oak cut at 23 heights: 6 overlap before, by up to 121 mm; 16 now, by up to 122 mm |
| `a_sawn_dead_limb_shows_its_own_rings...` | The severed piece and its stub show a ring more or less | Of the 24 longest dead limbs 17 differ before, 19 now |

- **Maple and acacia move by the ceiling alone.** Without it, and with the resting left in, both read as before. The tallest quarter of the maples loses 0.8 % of its height, the shortest nothing, so they stand closer together. The arrested acacias are as flat as before, 0.671; those left to grow are flatter, 0.463 for 0.448, because their leaders slow.
- **The oak's stems and the dead limb's rings are faults master has too.** #601 cures the rings: with it none of the 24 differ. Of the stems #611, which stands on #601, cures the larger part. What stays is a pair of boughs whose colliders overlap before any cut.

Two more were red and are not any longer:

- `competition_peers_branch_apart...` asked three named pairs. It asks 24 now, at the same 0.05 m for each tree of a pair: 20 pairs kept it before, 21 do now. At the rate before, chance alone leaves fewer than 15 one time in a hundred, and 15 is what the test asks. None may lean the wrong way.
- `points_once_refused_for_their_plate...` has two new points in place of 3 and 10, which were dead stumps before and now live with roots that fit. The new ones were refused by the engine from before that cure, as the test needs.

## Two forms that were tried and dropped

- **A factor instead of a ceiling.** The Scots pine's limbs then stood up to 3.4 m above its leader. A pine lacks carbon all its life, and the sharing of carbon already goes by surplus, so a leader once overtopped was held back twice.
- **Every losing tip rests until it is bare.** Tips in deep shade then lived on, and four existing tests turned it down.

## Not measured

The `space_hash` lines `docs/evidence-retention.md` asks for: that example is no longer in the repository. Speed was not measured.
