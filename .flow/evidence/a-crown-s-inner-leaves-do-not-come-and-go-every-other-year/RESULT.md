# A crown's inner leaves: cause, law and what it changes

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

## The law (built in `99f8bd8d5`)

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

The pine's gain holds on all eight seeds; its cause is below.

Rejected: renewing in plain proportion to earnings over cost. It also cures the beech, but the leaves it keeps at a loss drain the tree: on the preset seeds the Japanese maple lost 40 % of its leaves and 18 % of its height, laurelin 33 % and 26 %.


Other slopes also cure the beech: opening by the surplus over what was earned (0.87 / 0.40 / 1.73 %), and steeper renewal, which shrinks the trees more. None was fitted. Filling is full at twice the cost because each square metre's surplus then pays for a whole new one beside it.

## A limb that no longer pays goes (`40a5639ab`; which costs count is open)

The figures further down this page were taken before this rule and will be replaced when it is settled.

A limb used to be shed only with no leaf at all and no live tip, two years on end. Leaves now thin by degree, so that almost never came and long limbs hung on with one tuft ([pine 8 and 15, laurelin 15](thin-limbs-before-after.jpg)). Each side limb is now judged with all it carries: what its leaves earn against what they and the wood that is there cost, over the same two years.

A first form (`e7e7f8846`) also shed shoots that had no leaf yet. It cost Chamaerops 93 % and Yucca brevifolia 88 % of their leaves, and lasted one commit.

The rule bares the lower half of the test rosemary, an evergreen ([sheet](rosemary-rules.jpg)). Three readings of the cost of leaves, measured:

| Limbs under a tenth of their peak leaf, per tree | Scots pine | Norway spruce | Laurelin | Beech |
|---|---|---|---|---|
| Old law | 5.5 of 73 | 6.8 | 1.9 | 3.3 |
| New leaf law, old limb rule | 7.0 of 80 | 6.4 | 1.8 | 2.5 |
| A: leaves at full cost (built) | 4.1 of 77 | 0.9 | 0.9 | 1.9 |
| B: leaves at their upkeep | 5.7 of 78 | 4.1 | 1.3 | 2.1 |
| C: as A, after the leaves' own life | 6.3 of 79 | 4.0 | 0.9 | not measured |

## The pine: more needles drawn, hardly more grown

Its leaf area grows only 2.6 % (183.7 to 188.4 m², mean of seeds 1 to 8). A needle shoot is drawn only where a leafy twig has length for it, and the pine always has more needle area than its leafy twigs have room for. The old rule left many twigs bare. Now about 27 % more pieces of branch carry needles (seed 1: 10,111 to 12,840), so more of the same area is drawn.

Leaf area of the other three, same seeds: cherry 89.0 to 95.0 m² (+6.7 %), beech 351.5 to 326.0 (-7.3 %), laurelin 708.1 to 672.0 (-5.1 %). The other species' leaf area and every build time are still to be measured.

## The four species over 5 %, before and after

Preset age, seeds 42, 8 and 15, before above, after below: [beech](european-beech-before-after.jpg), [pine](scots-pine-before-after.jpg), [cherry](yoshino-cherry-before-after.jpg), [laurelin](laurelin-before-after.jpg).

- Beech: same trees, slightly more open; the 7 % is hard to see.
- Pine: same trees, crown a little denser. Seeds 8 and 15 show thin, nearly bare limbs under the crown that were not there before.
- Cherry: blossom slightly denser, crown a little lower. Seed 8 changes its outline.
- Laurelin: seed 8 loses part of its flat top and shows a gap; seed 15 gains one thin low limb with a single tuft.

Because of those thin limbs, limbs on the stem with under a tenth of their peak leaf were counted, mean per tree over six seeds and the 11 years around the preset age:

| Species | Before | After |
|---|---|---|
| Scots pine | 5.45 of 72.7 limbs | **6.98 of 79.5** |
| ordinary | 0.21 | 0.48 |
| European beech | 3.32 | 2.53 |
| Laurelin | 1.91 | 1.79 |
| Yoshino cherry | 1.52 | 0.98 |
| Japanese maple | 1.79 | 1.03 |
| Norway spruce | 6.79 | 6.38 |
| Telperion | 3.44 | 3.05 |
| Weeping willow | 0.94 | 0.67 |
| Oregon white oak | 0.20 | 0.15 |
| silver birch | 0.65 | 0.65 |

So such limbs are not new, and most species have fewer. The pine has more, and seed 15 most of all (6 before, 15 after at its preset age).

## Old trees still shed their lower limbs

Beech, oak and pine at 100 and 150 years, seeds 42, 8 and 15. The lowest living limb stays within 0.15 m of where it was, but for beech 42 (2.16 to 1.28 m, one limb kept that was shed before). Limbs shed from the stem by 150:

| | Before | After |
|---|---|---|
| Beech | 15 / 20 / 22 | 15 / 22 / 18 |
| Oak | 18 / 14 / 33 | 22 / 19 / 30 |
| Pine | 202 / 227 / 239 | 166 / 190 / 219 |

Two things did change. The pine sheds 8 to 18 % fewer limbs. And more small twigs inside the crown stay alive nearly bare: at 150 the pine has 704 to 1,072 of them where it had 152 to 251, of 8,000 to 11,000 pieces; the oak 730 to 1,233 where it had 198 to 759, of 28,000 to 38,000. Heights at 150 are 0.7 to 4.5 % lower.

## R5: the library species

The live site publishes only the shipped presets. The wider set is the 190 species of `publish-set.json` on `origin/species/pilot-ten-approved`, each measured on its own seed from its age to four years on. Over 2 %: 70 before, 17 after.

Bismarckia 32.3, Pandanus 29.4 (was 15.6), Syagrus 26.8, Roystonea 26.5, Cocos 25.7, Washingtonia filifera 23.7, Laurus nobilis 19.7 (was 15.6), Hibiscus 18.2 (was 31.2), Corylus 15.5 (was 23.4), Phoenix canariensis 14.6, Trachycarpus 14.5, Yucca brevifolia 12.0, Washingtonia robusta 11.5, Chamaerops 4.3, Rhus typhina 4.0, Plumeria 3.8 (was 1.1), Buxus 3.8 (was 3.2).

The palms' figures do not change at all. Cocos and Trachycarpus keep a nearly steady leaf count, so a small crown climbing through the cells is the likely reading, not proven. Hibiscus still rises in two-year steps and Laurus drops in single years, under both laws; the cause is not known.

Leaves, height or width moving by more than 10 % (one seed each, so part of this is one specimen's chance): 24 species.

| Species | Leaves | Height | Width |
|---|---|---|---|
| Quercus ilex | -29.0 % | +4.2 % | -0.3 % |
| Crataegus monogyna (owner-accepted pilot) | -22.0 % | 0 | +0.6 % |
| Quercus suber | -21.6 % | -0.8 % | +0.4 % |
| Ceratonia | -20.7 % | -0.1 % | -2.5 % |
| Philadelphus | -16.1 % | 0 | +0.5 % |
| Metrosideros | -16.1 % | -2.5 % | -1.3 % |
| Hibiscus | -13.5 % | 0 | +0.3 % |
| Ficus macrophylla | -13.3 % | -0.9 % | +1.8 % |
| Ilex aquifolium | -12.8 % | 0 | -0.1 % |
| Artocarpus | -12.4 % | -0.9 % | +1.2 % |
| Cedrus libani | -11.6 % | -0.3 % | -2.8 % |
| Ligustrum | -11.4 % | 0 | +0.7 % |
| Carya ovata | -0.5 % | -7.3 % | -17.4 % |
| Pinus cembra | +9.6 % | +10.2 % | -0.9 % |
| Fraxinus | +10.1 % | -5.1 % | -4.1 % |
| Sequoia | +10.3 % | +2.1 % | +1.5 % |
| Swietenia | +10.3 % | -0.6 % | -2.0 % |
| Eucalyptus globulus | +12.2 % | +2.5 % | +4.6 % |
| Agathis | +12.3 % | -0.5 % | +4.3 % |
| Pinus mugo | +12.4 % | -6.5 % | +1.4 % |
| Hesperocyparis | +13.4 % | -0.5 % | -1.5 % |
| Eucalyptus deglupta | +15.4 % | +0.5 % | +1.0 % |
| Aloidendron | +23.0 % | +29.3 % | -4.8 % |
| Pandanus | +47.1 % | +13.3 % | +0.1 % |

The median change is 0, and 129 of 190 stay within 5 % on all three.
