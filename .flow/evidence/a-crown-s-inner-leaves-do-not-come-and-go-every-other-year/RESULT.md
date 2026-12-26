# A crown's inner leaves: cause, and the law proposed

Base `885b5089d` (after the straight spruce, #388). Measured with `crates/telperion-core/examples/leaf_years.rs`, which draws each year of one growing tree and counts its leaves in half-metre cells as the spec defines.

## On the new base

The defect is worse than the spec's figures, which were taken on 0.6.0.

| Beech, ages 20 to 60 | Worst triple | Mean | Triples over 2 % |
|---|---|---|---|
| seed 42 (the preset's) | 41.99 % | 18.48 % | 23 of 41 |
| seed 8 | 30.96 % | 14.30 % | 22 of 41 |
| seed 15 | 25.26 % | 12.03 % | 28 of 41 |

Every other shipped species, on its preset seed for 8 years after its preset age, stays under 2 %: laurelin 1.55, telperion 1.43, Japanese maple 0.97, weeping willow 0.95, Yoshino cherry 0.75, date palm 0.71, silver birch 0.65, Oregon white oak 0.36, ordinary 0.23, Scots pine 0.07, Norway spruce 0.03 %.

## R1: the cause

Each year the grower asks one yes-or-no question of every piece of branch: did a square metre of its leaves earn more than its break-even cost? Yes: it renews every leaf it shed and may refill all its empty room. No: it renews nothing (`run_pass2b_turnover` in `pass2.rs`, and the bearer sink in `sinks.rs`). A beech sheds all its leaves each year, so "no" means bare in one step.

The light it is judged by is the light under last year's leaves. A full inner crown shades itself below break-even, so nearly all of it goes bare. The next year is bright, so nearly all of it fills. That is a two-year cycle, and it grows as the crown closes.

One inner limb of the default beech (135 pieces, seed 42, leaving the trunk at 3.3 m). Means over its pieces; earnings and break-even in kg of carbon per m² of leaf a year:

| Year | Leaf at start, m² | Light | Earned | Break-even | Pieces above break-even | Leaf at end, m² |
|---|---|---|---|---|---|---|
| 40 | 11.6 | 0.081 | 0.194 | 0.156 | 122 of 135 | 16.3 |
| 41 | 16.3 | 0.056 | 0.138 | 0.156 | 39 | 9.8 |
| 42 | 9.8 | 0.099 | 0.222 | 0.156 | 132 | 21.1 |
| 43 | 21.1 | 0.047 | 0.112 | 0.155 | 30 | 7.8 |
| 44 | 7.8 | 0.115 | 0.243 | 0.155 | 135 | 21.3 |
| 45 | 21.3 | 0.045 | 0.108 | 0.155 | 30 | 7.8 |
| 46 | 7.8 | 0.116 | 0.245 | 0.156 | 135 | 21.1 |
| 47 | 21.1 | 0.044 | 0.107 | 0.158 | 30 | 7.8 |
| 48 | 7.8 | 0.112 | 0.240 | 0.164 | 135 | 21.1 |

The break-even hardly moves; the light swings, and the leaves with it.

Over the whole tree, years 40 to 48: of 5,474 times a leafy piece fell below break-even, it was bare the next year 5,473 times. Of 5,203 times a bare piece rose above it, it was in leaf the next year 5,185 times, 4,416 of them to its full room.

Making the question one of degree, and changing nothing else, removes the cycle (below), which confirms the cause.

## The law proposed (probed, not built)

Both answers become shares, from quantities the grower already has. No new parameter, no memory, no species branch.

- **Below break-even** a piece's break-even cost has two parts: its own leaves and twigs, and its share of the wood that carries them. A piece that earns both renews all it shed. One that does not even earn its own leaves renews none. Between them it renews the share of the wood's part that it pays.
- **Above break-even** it opens new shoots in its empty room in the share its surplus is of its cost, all of it from twice the cost up.

A part of a shoot is settled by a keyed draw, as the bearer sink does today. A limb that keeps losing thins over several years and still dies.

| Probe | Beech worst, seeds 42 / 8 / 15 | Triples over 2 % |
|---|---|---|
| base | 41.99 / 30.96 / 25.26 % | 73 of 123 |
| renewal by degree only | 38.15 / 26.63 / 23.97 % | 59 |
| opening by degree only | 6.49 / 2.62 / 5.62 % | 23 |
| **both** | **0.54 / 0.51 / 1.59 %** | **0** |

With both, no other shipped species rises by more than 0.3 points on its preset seed (ordinary, 0.23 to 0.53 %).

Size at the preset age, change of the mean over seeds 1 to 8 (one age, leaves counted, not yet leaf area or build time):

| Species | Leaves | Height | Width |
|---|---|---|---|
| European beech | -7.3 % | -1.3 % | -1.2 % |
| Scots pine | **+18.9 %** | -1.1 % | -0.7 % |
| Yoshino cherry | **+8.0 %** | -4.0 % | -1.2 % |
| Laurelin | -5.1 % | -5.1 % | -4.9 % |
| Japanese maple | -3.2 % | -3.1 % | -4.0 % |
| Telperion | -0.4 % | -3.8 % | -4.5 % |
| Weeping willow | -2.1 % | -1.5 % | -2.7 % |
| silver birch, ordinary, oak, spruce, date palm | 0 to +1.8 % | -0.4 to +0.1 % | -0.3 to +0.7 % |

The pine's gain holds on all eight seeds. Why it is so much larger than the others' is not known yet.

Rejected: renewing in plain proportion to earnings over cost. It also cures the beech, but the leaves it keeps at a loss drain the tree: on the preset seeds the Japanese maple lost 40 % of its leaves and 18 % of its height, laurelin 33 % and 26 %.
