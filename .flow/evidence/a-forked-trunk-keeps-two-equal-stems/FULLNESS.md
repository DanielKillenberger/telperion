# The fullness of the ghost gum's crown, 24 Dec 2026

A diagnosis from try 22 of `LIMBS.md`: values only, 20 tries, the 180-year tree, seeds 1 to 3. Sheets: `FULL-sheet.jpg`, and `FULL-60.jpg` for 60 years.

## Result

Three form rows open the crown (A20). The thin branches inside fall from 30 + 57 to 10 + 11, the leaf area index from 4.0 to 2.4 and the leaves from 1,231,000 to 700,000. Three
strong limbs can be told apart, the inside is bare, sky shows through, and the tree is 27.3 m tall for 27.0 measured. Not yet as in the photograph: the trunk is 127 cm for 141 (try 22 had
157), the leaves sit in small tufts strung along the outer branches and not in large clouds, the crown is a vase and not a round head, and the lowest limbs still leave the trunk as a
bundle of similar ones. The outer leaves fall from 0.73 to 0.64, since leaves in the middle of the open crown now get light.

| row | try 22 | A20 | what shows that it matters |
|---|---|---|---|
| `crownClearFrac` | 0.44 | 0.6 | alone (A3): thin branches on the limbs 57 to 30, trunk 157 to 139 cm, bare 0.60. At 0.65 (A18) the trunk falls to 118 cm |
| `paStepBranch` | 0.2 | 0.35 | alone (A6): strong limbs 2 to 3, index 4.0 to 3.1. At 0.5 (A8) the strong limbs are gone |
| `fineShootLeafM2` | 0.05 | 0.14 | on top of the other two (A7 to A15): thin 24 + 45 to 16 + 25, and the first pictures with sky and tufts |

`fineShootLeafM2` 0.14 is fitted by eye and high: about 60 drawn leaves on a shoot of 9 cm. Of the nine families I had at hand eight have 0.009 to 0.042 and one has 0.12. With 0.09 on
14 cm (A17) the limbs stay strong but the thin branches stay too (27 + 41).
No effect at all: `budStockPerM` and `budDecayRate` (A4, same tree). `branchReadiness` below 1.1 takes the strong limbs away (A5, A10), as before.

## What lets a weak inner branch die

A leaf is replaced only while its light pays its break-even (`grow/pass2.rs`, `want`), and a shoot tip dies when its own light does not. A branch is dropped only when it has carried no leaf and
no living tip for 2 years (`bare_shed_years`); nothing drops a thin branch for being thin, or for being outgrown by its neighbour. So a thin inner branch lives as long as anything at its end gets
light. The break-even (`traits.rs`, `break_even_c`) is the leaf's cost over its life, its upkeep, and the sapwood on its way to the ground. On paper, with the gum's values, before the loss with height, a leaf 5 m along the wood pays from about 4 % of full light and one 25 m out from about
11 %: an inner leaf is the cheap one. Only one rule turns this round: below `crownClearFrac` of the height the break-even is multiplied, up to 4 + `crownClearStrength` times at the ground.
Rows that set it: `crownClearFrac`, `crownClearStrength`, `apicalControl` (a credit for the shared stem) and `heightScale` in the form; `lightHalf`, `pMax`, `lmaC`, `leafYears`,
`leafDarkRespRate`, `fineRootRatio`, `leafPerSapwood`, `sapwoodRings` and `sapwoodResp` in the wood.
Read in the code and calculated, not proved by a changed run.

## Physiology rows: none moved in A20

| row | today | source | tried |
|---|---|---|---|
| `leafYears` | 2 | about 1 year for some leaves, none over 18 months, *Eucalyptus miniata* and *E. tetrodonta* near Darwin: "Does irrigation affect leaf phenology in deciduous and evergreen trees of the savannas of northern Australia", abstract as shown by the search, https://acnpsearch.tweb-dev.unibo.it/singlejournalindex/57081945. The page itself did not open, so authors and journal are not confirmed | 1 (A1, A9): the tree stays small, 21 to 22 m, and is not more open |
| `lmaC` | 0.03 (about 60 g of leaf a m2) | 145 to 188 g a m2 in *E. tetrodonta* at 1,000 to 1,700 mm of rain, read off Fig. 3's upper panel, Prior, Bowman and Eamus 2005, Aust. J. Bot. 53, 323-335, https://opus.lib.uts.edu.au/bitstream/10453/3763/3/2005000656.pdf. About 0.085 kg of carbon, taking half the mass as carbon | 0.085 (A13, A14): the tree starves at 10 m |
| `leafPerSapwood` | 0.331 | 0.309 for whole trees, over 184 Australian evergreen species, https://pmc.ncbi.nlm.nih.gov/articles/PMC4377269 | not tried, already near |
| `lightHalf`, `pMax` | 0.095, 0.45 | none found | left alone |

The gum's leaf is less than half as heavy as any value found for a savanna eucalypt. Raising it alone kills the tree, because upkeep is charged by leaf carbon and `pMax` stays: on paper a leaf 25 m out then never
pays, even in full light. The leaf rows belong together and need one sourced set for a eucalypt. The *Corymbia aparrerinja* measurements exist (Cernusak et al. 2011, Agric. For. Meteorol. 151, 1462-1470), but the
copy I tried refused the fetch.

## Leaf area index of the real tree

For ghost gum or arid woodland: **unknown**, no value found. The nearest is about 1.0 at the end of the wet season over all the ground, eucalypt open forest near Darwin (O'Grady et al. 2000, Aust. J. Bot. 48,
629-638, abstract, https://www.publish.csiro.au/BT/BT99022). A savanna site in the same region has a canopy density of 47 % (Prior et al., Table 1, site 1). Divided, that is about 2 under the crowns: my arithmetic
over two studies, in a much wetter place. A20 has 2.4, today's gum 2.1, try 22 4.0.

## 60 years

Seeds 1 to 4 are the seed numbers themselves; on the 180-year sheet seeds 1 to 3 are 3, 103 and 203. The trees are 10.6 to 14.6 m tall with trunks of 40 to 51 cm, clear stems and separate leafy limbs. Seed 4 differs: a thin crooked stem,
curling low branches and few leaves. The crown is dense at this age (index 7.6 over seeds 3, 103 and 203).

## Table

Medians of three trees, limbs as in `LIMBS.md`. `FULL-tries.txt` has each try's rows; the names are short forms, and A19 changed only `crownClearFrac` and `wanderHi` against A15.

| tree | thin off trunk + limbs | strong limbs | five hold | leaf area index | leaves | forks | wander | bare | outer | height m | width m | trunk cm |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| today | 14 + 46 | 1 | 0.37 | 2.1 | 583k | 3 | 1.07 | 0.23 | 0.37 | 23.7 | 35.7 | 117 |
| 22 | 30 + 57 | 2 | 0.62 | 4.0 | 1231k | 9 | 1.15 | 0.44 | 0.73 | 25.4 | 33.3 | 157 |
| oak150 | 50 + 42 | 0 | 0.24 | 4.3 | 470k | 7 | 1.08 | 0.40 | 0.73 | 24.9 | 32.8 | 181 |
| beech | 26 + 53 | 1 | 0.49 | 17.1 | 92k | 3 | 1.11 | 0.33 | 0.48 | 13.2 | 11.7 | 43 |
| A1 leafYears1 | 22 + 40 | 1 | 0.45 | 3.9 | 726k | 9 | 1.09 | 0.39 | 0.76 | 20.9 | 27.1 | 120 |
| A2 shootleaf.03 | 38 + 63 | 0 | 0.34 | 4.0 | 1098k | 9 | 1.12 | 0.43 | 0.76 | 25.2 | 30.3 | 146 |
| A3 clear.6 | 27 + 30 | 2 | 0.55 | 3.7 | 940k | 8 | 1.16 | 0.60 | 0.81 | 25.0 | 29.6 | 139 |
| A4 buds40,decay.2 | 30 + 57 | 2 | 0.62 | 4.0 | 1231k | 9 | 1.15 | 0.44 | 0.73 | 25.4 | 33.3 | 157 |
| A5 ready.8,abort.6 | 42 + 56 | 0 | 0.27 | 4.8 | 981k | 5 | 1.16 | 0.47 | 0.66 | 30.9 | 28.3 | 138 |
| A6 insSlope,step | 30 + 55 | 3 | 0.68 | 3.1 | 1097k | 8 | 1.15 | 0.34 | 0.61 | 27.5 | 34.1 | 150 |
| A7 clear.55,step.35 | 24 + 45 | 4 | 0.76 | 2.7 | 908k | 8 | 1.17 | 0.46 | 0.66 | 27.2 | 31.6 | 136 |
| A8 A7+step.5 | 29 + 50 | 0 | 0.19 | 4.0 | 857k | 6 | 1.22 | 0.49 | 0.72 | 27.3 | 29.6 | 134 |
| A9 A7+leafYears1 | 26 + 34 | 0 | 0.30 | 3.6 | 562k | 8 | 1.13 | 0.50 | 0.79 | 22.3 | 25.4 | 107 |
| A10 A7,ready.9 | 29 + 43 | 0 | 0.19 | 4.1 | 822k | 5 | 1.15 | 0.49 | 0.67 | 29.5 | 25.7 | 131 |
| A11 A7,acro.6 | 24 + 51 | 4 | 0.76 | 2.8 | 901k | 8 | 1.14 | 0.44 | 0.67 | 27.3 | 32.1 | 137 |
| A12 A7,shootleaf.08 | 23 + 25 | 2 | 0.66 | 3.0 | 937k | 8 | 1.22 | 0.46 | 0.69 | 27.0 | 32.7 | 143 |
| A13 A7,lma.085 | 2 + 4 | 2 | 0.60 | 2.7 | 75k | 8 | 1.09 | 0.30 | 0.79 | 10.2 | 10.6 | 37 |
| A14 A12,lma.085,ly1.5 | 0 + 0 | 2 | 0.74 | 2.0 | 18k | 1 | 1.06 | 0.17 | 0.75 | 9.8 | 7.3 | 20 |
| A15 A7,shoot.14 | 16 + 25 | 3 | 0.64 | 2.8 | 848k | 4 | 1.38 | 0.41 | 0.66 | 26.4 | 32.1 | 137 |
| A16 A12,abort.55 | 22 + 9 | 1 | 0.38 | 2.9 | 934k | 5 | 1.27 | 0.53 | 0.71 | 26.9 | 31.7 | 145 |
| A17 A12,shootlen.14 | 27 + 41 | 3 | 0.80 | 2.5 | 909k | 8 | 1.23 | 0.44 | 0.67 | 28.0 | 34.1 | 136 |
| A18 A15,clear.65 | 10 + 7 | 2 | 0.49 | 2.5 | 587k | 7 | 1.17 | 0.48 | 0.74 | 27.5 | 28.7 | 118 |
| A19 A15,clear.65,wHi2.5,ready1 | 8 + 12 | 2 | 0.49 | 2.1 | 598k | 5 | 1.24 | 0.52 | 0.76 | 28.6 | 30.9 | 121 |
| A20 A15,clear.6 | 10 + 11 | 3 | 0.58 | 2.4 | 700k | 5 | 1.28 | 0.43 | 0.64 | 27.3 | 33.2 | 127 |
| y60 | 1 + 3 | 4 | 0.67 | 7.6 | 242k | 5 | 1.09 | 0.50 | 0.80 | 12.3 | 12.0 | 51 |

- **thin**: living axes longer than 1 m and thinner than a tenth of the trunk, off the trunk + off the inner half of the five thickest limbs.
- **strong limbs**: axes off the trunk at least a third as thick as it, 3 % of the height out.
- **leaf area index**: one side of all drawn leaves over the ground inside the crown's outline, read in 36 directions.

## Recommendation: one sourced set of leaf rows for the eucalypts (host, 24 Dec 2026: not now)

The gum's leaf rows (`lmaC`, `leafYears`, `pMax`, `lightHalf`, `leafDarkRespRate`) belong together and should move together, from one source. The measurements for this very species are in Cernusak et al. 2011,
Agric. For. Meteorol. 151, 1462-1470, which needs library access; no value from it was read or used here. Until then the builder's leaf rows stay.
