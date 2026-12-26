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


Rejected: renewing in plain proportion to earnings over cost. It also cures the beech, but the leaves it keeps at a loss drain the tree: on the preset seeds the Japanese maple lost 40 % of its leaves and 18 % of its height, laurelin 33 % and 26 %.

Other slopes also cure the beech: opening by the surplus over what was earned (0.87 / 0.40 / 1.73 %), and steeper renewal, which shrinks the trees more. None was fitted. Filling is full at twice the cost because each square metre's surplus then pays for a whole new one beside it.

## A limb that no longer pays goes (`8625418fa`)

A limb used to be shed only with no leaf at all and no live tip, two years on end. Leaves now thin by degree, so that almost never came and long limbs hung on with one tuft. Each side limb is now judged with all it carries: what its leaves earn against the upkeep of those leaves and the wood that is there, over the same two years. Building a leaf is judged once, when it is renewed. No new parameter, leaf count or species branch.

Three ways to charge for the leaves were measured. Limbs on the stem with under a tenth of their peak leaf, mean per tree over six seeds and the 11 years around the preset age:

| Rule | Scots pine | Norway spruce | Laurelin | Beech |
|---|---|---|---|---|
| Old law | 5.5 of 73 | 6.8 | 1.9 | 3.3 |
| New leaf law, old limb rule | 7.0 of 80 | 6.4 | 1.8 | 2.5 |
| A: leaves at full cost | 4.1 of 77 | 0.9 | 0.9 | 1.9 |
| **B: leaves at their upkeep (built)** | 5.7 of 78 | 4.1 | 1.3 | 2.1 |
| C: as A, after the leaves' own life | 6.3 of 79 | 4.0 | 0.9 | not measured |

A clears most, but bares the lower half of an evergreen shrub ([rosemary](rosemary-rules.jpg)), so the host chose B (26 Dec 2026). With B the other shipped species go: Japanese maple 1.79 to 1.03, telperion 3.44 to 2.47, weeping willow 0.94 to 0.58, Yoshino cherry 1.52 to 1.02, silver birch 0.65 to 0.53, oak 0.20 to 0.15, ordinary 0.21 to 0.47.

A part that does not pay is left out of its bearer's sum, because it goes by itself. A limb whose parts lose in turn could then stay although the whole loses. Counted on eleven shipped species, two seeds each, from the first year to 61: of about 42,000 limb-years with leaf, 110 were such a first year, 14 a second, 3 a third and none longer. So no limb is held that way, and a sound one is not lost with a poor one.

A first form (`e7e7f8846`) also shed shoots that had no leaf yet. It cost Chamaerops 93 % and Yucca brevifolia 88 % of their leaves, was caught by the library run, and lasted one commit.

## R2: the beech, and the other shipped species

| Beech, ages 20 to 60 | Worst triple before | After | Triples over 2 %, before and after |
|---|---|---|---|
| seed 42 | 41.99 % | 0.52 % | 23 / 0 of 41 |
| seed 8 | 30.96 % | 0.50 % | 22 / 0 |
| seed 15 | 25.26 % | 1.52 % | 28 / 0 |

Worst of the others after: date palm 0.71, weeping willow 0.62, ordinary 0.53 (0.23 before, the largest rise), silver birch 0.35, oak 0.18, laurelin 0.13, telperion 0.09, spruce 0.06, pine, maple and cherry 0.00 %.

Kept test (R4): `crates/telperion-core/tests/leaves_stay.rs`.

## R6: size, leaf area and build time

Mean over seeds 1 to 8 at the preset age.

| Species | Leaves drawn | Height | Width | Leaf area, m² |
|---|---|---|---|---|
| European beech | **-7.3 %** | -1.5 % | -1.0 % | 351.5 to 326.1 (**-7.2 %**) |
| Scots pine | **+19.0 %** | -1.1 % | -0.6 % | 183.7 to 188.5 (+2.6 %) |
| Yoshino cherry | **+8.2 %** | -4.0 % | -1.4 % | 89.0 to 95.0 (**+6.7 %**) |
| Laurelin | **-5.1 %** | -5.0 % | **-5.1 %** | 708.1 to 671.8 (**-5.1 %**) |
| Japanese maple | -3.2 % | -3.1 % | -4.2 % | 168.2 to 162.8 (-3.2 %) |
| Telperion | -0.3 % | -3.8 % | -4.5 % | 666.1 to 663.9 (-0.3 %) |
| Weeping willow | -2.1 % | -1.5 % | -2.7 % | 244.0 to 238.9 (-2.1 %) |
| silver birch | +1.8 % | +0.1 % | 0 | 184.1 to 187.3 (+1.7 %) |
| ordinary | +1.4 % | +0.1 % | +0.7 % | 132.7 to 134.5 (+1.4 %) |
| Oregon white oak | +0.8 % | 0 | +0.1 % | 151.3 to 152.6 (+0.9 %) |
| Norway spruce | +0.5 % | -0.4 % | -0.3 % | 481.7 to 482.6 (+0.2 %) |
| date palm | 0 | 0 | 0 | 118.0 to 118.0 |

Over 5 %, and why:

- **Beech, laurelin:** the old rule refilled every room in a bright year. The mean year now holds what the light pays for.
- **Cherry:** twigs just under break-even keep part of their leaf instead of none.
- **Pine:** hardly more leaf, but drawn on more twigs. Needles are drawn only where a leafy twig has length for them, and the pine always has more needle area than room. About 27 % more pieces now carry needles (seed 1).

The host saw these four on three seeds and moved no form row (26 Dec 2026): [beech](european-beech-before-after.jpg), [pine](scots-pine-before-after.jpg), [cherry](yoshino-cherry-before-after.jpg), [laurelin](laurelin-before-after.jpg). Some [thin limbs](thin-limbs-before-after.jpg) are still there: pine 15 has one low limb with a tuft that it did not have before.

**Wood to draw.** The weeping willow's crown keeps more shaded shoots, so its wood curve has 7.4 % more points at age 40 (45,430 to 48,791, mean of 25 seeds). Five other caps in `tests/organic_twigs.rs` were over by less than 5 %: three on the test's own willow, the willow's wood vertices (154,882 to 164,050) and the spruce's curve points (218,442 to 221,214). All six are now 3.2 % over the new figure; the other 42 hold.

**Build time.** Whole build with leaves at the preset age, on the CPU, ms. Median of 18 builds before and 18 after, taken in turns beside other light work on the desk:

| Species | Before | After | |
|---|---|---|---|
| ordinary | 59 | 60 | +1.4 % |
| Oregon white oak | 65 | 66 | +0.5 % |
| Norway spruce | 413 | 429 | +3.8 % |
| Scots pine | 484 | 496 | +2.6 % |
| Japanese maple | 208 | 195 | **-6.1 %** |
| European beech | 185 | 183 | -0.9 % |
| silver birch | 123 | 124 | +1.3 % |
| Weeping willow | 179 | 169 | **-5.4 %** |
| date palm | 56 | 56 | +0.9 % |
| Yoshino cherry | 258 | 262 | +1.8 % |
| Telperion | 962 | 889 | **-7.6 %** |
| Laurelin | 802 | 745 | **-7.0 %** |

The four over 5 % are faster; limbs in debt are shed, so fewer pieces are carried from year to year. That reason is read from the rule, not measured. No species is slower by more than 3.8 %.

## A leaf life of part of a year

A leaf life such as 1.5 years drops half a shoot of leaf at a time. The old rule rounded that to whole shoots before renewing it, so two spruces a billionth of a year apart in leaf life lost 2 shoots or 1, and drifted apart: the drawn crown jumped by up to 5.1 % of its evergreen leaf (median of 25 seeds). With renewal by share and the rounding kept, that grew to 7.9 %. In a leaf life's last part of a year each shoot now stays or falls whole, by a keyed draw, with its leaf and its wood, and what falls is what may be renewed. A piece of branch that pays keeps its shoots and their leaf. The jump is 0 on all 25 seeds.

Every shipped species keeps its leaves for whole years, so this moves none of them.

## Four tests outside the core that judged one tree

The full gate failed four of them. Each was run on 25 seeds, on master and on this branch. The two laws give the same means, so each failure was the chance of one tree. No bar moved; each test now takes a mean over a fixed set that starts with the tree it had. So that a mean hides no fault of one tree, no birch or cherry may be off by more than twice the bar by itself, a cherry counts its errors up and down alike, and no side of the trunk may be smooth.

| Test, bar | Seeds that pass alone, master / here | Mean, master / here | Now |
|---|---|---|---|
| Sight, birch at half and twice the height: error 0.12 and 0.045, worse than unscaled by 0.007 and 0.003 | 8 / 10 | error at twice 0.043 / 0.042 | five birches |
| Bark, a pine's furrows keep half their depth to 5 m | 14 / 14 | | four sides of the trunk: 21 / 22 pass |
| A birch of 40 years from 60 m, cover 0.95 to 1.05 | 22 / 21 | 1.037 / 1.038 | three birches |
| A cherry through its season, petals' colour 0.9 to 1.1, cover within 0.07 | 16 / 10 | last petals' green 0.982 / 0.977 | three cherries |

Five birches on 600 lines at twice the height miss the truth by 0.043 on master and 0.042 here, and are worse than the unscaled ones by 0.0010 and 0.0008: sight is no less exact on the new trees.

Each new form was run once on a planted fault. Red: sight at half the height with the stretched ball taken for a round one (0.126); the birch drawn by both its crowns at once (0.80); petals a fifth darker (0.87). Sight at twice the height does not notice the round ball (0.043 both ways), and did not before; the test beside one limb does. The bark test had no planted fault: furrows that end at a distance leave a depth of nought there.

## R7, R8: what the owner looks at

- "Grow from here" on the built page, default settings, which is seed 1: [years 41 to 44](owner/beech-grow-from-here-41-to-44.jpg). Before, the trunk shows through in 41 and 43 and is covered in 42 and 44; after, the crown stays filled. On that seed 21 to 33 % of the leaves flipped before and at most 0.8 % do after. The film of 40 to 48 is in the ignored `raw/`. Recorded headless, because MergeFoundry's browser has no WebGPU adapter.
- One photograph beside one render, before and after, in `owner/`: beech, hawthorn, pine.

Photographs: beech by AnemoneProjectors, CC BY-SA 2.0 (`.flow/references/european-beech/README.md`); [hawthorn](https://commons.wikimedia.org/wiki/File:Crataegus_monogyna_in_flower_on_Smeardon_Down.jpg) by Nilfanion, CC BY-SA 3.0; [Scots pine](https://commons.wikimedia.org/wiki/File:Harilik_m%C3%A4nd_(pinus_sylvestris).JPG) by Janno Mikk, CC BY-SA 3.0. All cropped and resized.

## Old trees still shed their lower limbs

Beech, oak and pine grown to 150 years, seeds 42 / 8 / 15:

| | Lowest living limb, m | Limbs shed from the stem |
|---|---|---|
| Beech | 2.16 / 2.90 / 2.48 to 2.16 / 2.90 / 2.77 | 15 / 20 / 22 to 16 / 21 / 19 |
| Oak | 2.89 / 2.53 / 1.40, unchanged | 18 / 14 / 33 to 21 / 19 / 29 |
| Pine | 4.10 / 4.64 / 3.38 to 4.38 / 4.79 / 4.40 | 202 / 227 / 239 to 170 / 192 / 223 |

More small twigs inside the old pine stay alive nearly bare: 354 / 436 / 400 where there were 152 / 251 / 250, of 7,500 to 9,800 pieces. They do not show in [the pictures](scots-pine-150-years-before-after.jpg). Its leaf area at 150 goes from 240.9 / 167.4 / 152.5 to 220.4 / 165.8 / 142.8 m².

## R5: the library species

The live site publishes only the shipped presets. The wider set is the 190 species of `publish-set.json` on `origin/species/pilot-ten-approved`, each measured on its own seed from its age to four years on. Over 2 %: 70 before, 17 after. They get no further law work here.

| Species | Before | After |
|---|---|---|
| Bismarckia nobilis | 32.3 % | 32.3 % |
| Pandanus tectorius | 15.6 % | **32.1 %** |
| Syagrus romanzoffiana | 26.8 % | 26.8 % |
| Roystonea regia | 26.5 % | 26.5 % |
| Cocos nucifera | 25.7 % | 25.7 % |
| Washingtonia filifera | 23.7 % | 23.7 % |
| Hibiscus syriacus | 31.2 % | 18.2 % |
| Corylus avellana | 23.4 % | 15.6 % |
| Phoenix canariensis | 14.6 % | 14.6 % |
| Trachycarpus fortunei | 14.5 % | 14.5 % |
| Yucca brevifolia | 16.5 % | 12.0 % |
| Laurus nobilis | 15.6 % | 11.7 % |
| Washingtonia robusta | 11.5 % | 11.5 % |
| Chamaerops humilis | 4.3 % | 4.3 % |
| Rhus typhina | 8.5 % | 4.0 % |
| Plumeria rubra | 1.1 % | **3.8 %** |
| Buxus sempervirens | 3.2 % | 3.0 % |

- **The nine palms** do not change at all. A small crown climbing through the cells is the likely reading, not proven.
- **Pandanus** carries a few dozen heads at most, each of 1.15 m². Its heads were followed from year 33 to 41: each stays about three years, falls and does not come back, in all of the 89 read. One head more or less fills or empties a cell.
- **The others'** cause is not known.

Leaves, height or width moved by more than 10 % in 25 species, one seed each, so part of this is one specimen's chance. The median change is 0, and 129 of 190 stay within 5 % on all three.

| Species | Leaves | Height | Width |
|---|---|---|---|
| Quercus ilex | -29.9 % | +4.2 % | -0.4 % |
| Pandanus | -29.4 % | +0.3 % | -4.6 % |
| Quercus suber | -22.4 % | -0.8 % | +0.2 % |
| Crataegus monogyna (owner-accepted pilot) | -22.0 % | 0 | +0.6 % |
| Ceratonia | -21.0 % | -0.1 % | -2.4 % |
| Philadelphus | -16.1 % | 0 | +0.5 % |
| Metrosideros | -14.8 % | 0 | -1.1 % |
| Ficus macrophylla | -14.1 % | -1.0 % | +1.7 % |
| Hibiscus | -13.5 % | 0 | +0.3 % |
| Ilex aquifolium | -12.9 % | 0 | -0.2 % |
| Ligustrum | -11.4 % | 0 | +0.7 % |
| Cedrus libani | -11.3 % | -0.4 % | -3.9 % |
| Artocarpus | -11.2 % | -1.7 % | +0.6 % |
| Carya ovata | -0.5 % | -7.3 % | -17.4 % |
| Fraxinus | +10.0 % | -5.3 % | -3.9 % |
| Sequoia | +10.2 % | +2.1 % | +1.6 % |
| Picea pungens | +10.8 % | +2.7 % | +0.6 % |
| Swietenia | +11.4 % | -0.3 % | +5.2 % |
| Pinus mugo | +11.7 % | -6.3 % | +1.6 % |
| Eucalyptus globulus | +12.2 % | +2.8 % | +4.6 % |
| Hesperocyparis | +12.6 % | -0.4 % | -0.2 % |
| Agathis | +13.0 % | -0.4 % | +4.6 % |
| Eucalyptus deglupta | +15.3 % | +0.6 % | +1.1 % |
| Araucaria araucana | +16.0 % | +3.8 % | +10.6 % |
| Aloidendron | +26.1 % | +29.5 % | -6.2 % |

The [hawthorn](hawthorn-before-after.jpg) keeps its outline and its flowering outside on three seeds; its lower inside is more open. [Quercus ilex, Pandanus and Aloidendron](library-before-after.jpg): Aloidendron grows a clear trunk where it had none.
