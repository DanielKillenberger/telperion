# The beech's yearly carbon beside measured stands

29 Dec 2026. No product code: a throwaway build that writes the yearly books ([ledger.diff](ledger.diff), [ledger.py](ledger.py)). It tests the guess in [RULES.md](RULES.md) that our tree earns too little.

**The guess is wrong. Our beech earns enough, and from a set year it throws a third of it away.** Its shoot tips all die by a clock, `paAgingRate`: at 54 years today, at 85 with the new rows. After that nothing in the engine can use the surplus, so new wood falls to a third while income falls by a sixth. This explains the sudden end of growth. It does not explain the thin limbs or the low first limb. No sourced value for a wood row differs enough to matter.

## Ours beside measured

Beech in the wood (closeness 1), median of seeds 4, 304 and 604, five-year means. Each cell is **today / new rows**. gC a year for each square metre of the tree's own ground, which is its crown outline: 41 / 94 m² at 100 years.

| | 40 | 60 | 80 | 100 | 120 | Measured |
|---|---|---|---|---|---|---|
| Height, m | 10 / 13 | 15 / 22 | 15 / 30 | 15 / 32 | 15 / 32 | 15, 23, 29, 33, 35 (yield table) |
| Leaf area a m² | 8.1 / 4.9 | 5.4 / 4.4 | 5.2 / 3.7 | 5.0 / 3.3 | 4.8 / 3.2 | 6.4 Hesse, 5.0 Sorø |
| Leaf area a tree, m² | 200 / 197 | 236 / 302 | 227 / 343 | 219 / 320 | 211 / 305 | 174 to 242 Sorø † |
| Gross uptake | 1990 / 1360 | 1550 / 1230 | 1490 / 1120 | 1430 / 1020 | 1400 / 970 | 1620 Hesse, 1380 to 1790 Hainich, 1881 Sorø |
| Gross a tree, kgC | 50 / 56 | 66 / 88 | 65 / 108 | 63 / 99 | 62 / 96 | 65 to 91 Sorø † |
| Gross a m² of leaf | 246 / 277 | 281 / 295 | 285 / 302 | 289 / 306 | 293 / 309 | 253 Hesse †, 376 Sorø † |
| All respiration, of gross | 42 / 41 % | 34 / 42 % | 33 / 38 % | 33 / 38 % | 32 / 38 % | 47 to 52 % Hesse |
| of it leaves, gC | 218 / 132 | 146 / 117 | 139 / 100 | 135 / 90 | 130 / 85 | not found |
| of it living wood, gC | 122 / 91 | 113 / 125 | 104 / 133 | 99 / 118 | 95 / 111 | 227 ± 108 Sorø, trunks, growth included |
| To leaves; to fine roots the same | 242 / 147 | 162 / 130 | 155 / 111 | 149 / 100 | 144 / 95 | leaves 170 Hesse, 166 Hainich; roots 0.9 of leaves, Hainich |
| To trunk | 310 / 214 | 66 / 229 | 62 / 84 | 60 / 75 | 57 / 72 | about 310 Hesse † |
| To branches | 193 / 151 | 28 / 90 | 34 / 14 | 33 / 22 | 33 / 22 | about 65 Hesse † |
| **To all wood, with coarse roots** | 664 / 510 | **114** / 430 | **119 / 125** | **116 / 126** | **112 / 122** | 460 Hesse at 31 to 38 years, 201 ± 80 Hainich; above ground alone 340 ± 56 Hainich, 378 ± 60 Sorø |
| **Thrown away** | 0 / 0 | **602** / 0 | **579 / 341** | **567 / 305** | **558 / 294** | fruit, which we do not have: about 76 Hainich † |
| Branches in the wood above ground | .38 / .38 | .30 / .27 | .29 / .22 | .29 / .20 | .29 / .20 | .04 to .33, middle .14, 17 beeches of 106 to 114 years † |

† Worked out here: per tree is the stand divided by its 207 to 288 stems a hectare; the shares are the papers' own. Fruit is read off a figure.

- **Leaf mass:** 13 / 19 kg a tree at 100 years. We use one leaf for all light, 157 cm²/g. Measured: 84 in the sun, 197 in shade (Legner 2013); 172 for whole trees (Bartelink 1997).
- **Whole tree:** at 100 years and 54 cm the new rows weigh 2,370 kg dry above ground. The Czech equation gives 2,470.
- **The stands:** Hesse is 31 to 38 years old, Sorø about 90, Hainich mixed up to 234. None is a series of one stand by age.

## The largest deviation and its line

A tip's age goes up by `paAgingRate × (0.25 + 1.5 × age)` a year (`traits.rs`, `pa_step_yr`), so it is dead 1.297 / `paAgingRate` years after the seed, whatever it earns. The living tips of seed 4 with the new rows: 137 at 50 years, 29 at 70, 2 at 80, none at 100. None of them was too dark. From 69 to 73 years on (today 46 to 47) more than a tenth is thrown away.

What is left goes to `finalize_reserve_and_exude` (`deficit.rs`), which fills the reserve and drops the rest. Wood is only laid where new shoots and leaves need pipes or stiffness, so **without new shoots there are no wider rings.** Real beeches of that age keep laying wood. By 100 years the new rows have thrown away carbon for half as much wood again as the tree has.

## Each candidate alone

New rows, 100 years, three seeds. "Wood a metre" is the wood a limb carries for each metre of its length, on our own nodes; in brackets read as points like the scans, seeds 4 and 304.

| | Ours | Sourced | Height | Trunk, cm | Wood a metre | Limb / trunk | Lowest limb |
|---|---|---|---|---|---|---|---|
| New rows | | | 32.4 | 54 | 11 (8.0, 5.5) | .24 | .19 |
| Uptake, `pMax` | 0.45 | 0.57 to match Sorø; Hesse asks for less | 39.0 | 74 | 14 (8.6, 6.9) | .21 | .21 |
| Half light, `lightHalf` | 0.095 | none found; 0.06 tried | 35.2 | 65 | 14 | .22 | .20 |
| Leaf respiration | 0.9 | none found; a quarter less tried | 33.1 | 56 | 12 | .22 | .19 |
| Sapwood respiration | 0.022 | Sorø allows half more | 31.8 | 51 | 12 | .24 | .20 |
| Fine roots to leaves | 1.0 | 0.9 | 33.1 | 56 | 12 | .22 | .19 |
| Wood density | 580 | 585 | not run, 1 % | | | | |
| Tip clock | 85 years | longer; 150 tried | 35.2 | 70 | 24 (9.2, 9.8) | .22 | .19 |
| Wood's height | 0.5 | about the tree's own; 0.85 tried | 23.4 | 21 | 10 | none | .26 |
| Scans | | | 28 to 38 | 44 to 90 | (9 to 14) | .42 | .41 |

- **Too little light, too little from a leaf, too much upkeep, too much to roots, wood too dense: excluded.** Ours lie inside the measured range or err to the tree's favour. Leaves respire at a rate I could not check.
- **The clock** gives limbs the real amount of side wood and stops the waste (322 gC to wood at 100 years). But the tree is then 41 m at 120 years, where the table has 35, and its limbs stay thin.
- **No wood row moves,** so no other species changes. The four asked for, at their own closeness: oak, pine and spruce throw nothing away up to 120 years; the birch 16 % from 104 years, its own clock being 108.

## The lowest limb

**It does not live on too little light. Its light is right and in the wrong place.** Our leaves pay for themselves for a year from 4 % of full light, and for their breathing alone from 0.6 %. The usual figure for beech shade leaves is about 2 % (Packham 2012, second-hand). The lowest limb over 2 m of our three trees lives on 8 to 9 %. Legner's five beeches, 80 to 120 years and 30 m tall, carry their lowest leaves at about 5 to 10 % (read off a figure).

But there they hang at **0.55 to 0.67** of the height, ours at **0.2**. At 0.7 of the height theirs get about 10 %, ours 42 %. The cause is `TOP = 0.5` in `wood.rs`: our neighbours end at half the tree's height. Making them taller alone is no cure. At 0.85 the lowest limb rises only to .26 and the young crown gets so narrow that the tree earns 10 kgC a year instead of 99. Longer clock and higher uptake together bring back the height (36 m), not the limb (.18).

## Shortest next step

**One rule on paper: carbon that no shoot can use widens rings, on each limb by what that limb itself earned over its upkeep.** The books already hold that sum (`limb_account.rs`). At 100 years, after fruit, it would bring wood from 126 to about 310 gC, inside the measured range. Height would not change. By its size alone it would take the trunk from 54 to at most 66 cm. Whether it lifts limb over trunk from .24 towards .42 is not known; a throwaway trial answers it. Of the four species above only the birch would change, and only after 103 years.

The clock should wait for that: alone it makes the tree too tall. The first limb needs its own step, a wood that is as tall as the tree but lets the young crown live.

## What is weak here

- Own ground is the crown's outline by its longest reach, so it is too large and our figures a square metre too low. The per-tree figures do not depend on it.
- Three stands, three seeds. Hainich reports 201 for all wood in one paper and 340 above ground in another; ours is below both.
- Canopy openness (measured) and the engine's light are near, not the same. Legner reached five trees, one leaf at each level.
- 150 years for the clock is a trial value, not a measured one. "Sorø allows half more" rests on two trunks.
- Not found or not opened: Wutzler 2008 (the Czech equations stand in), leaf respiration by year, sapwood area by leaf area, fruit at Sorø, anything from Solling.

## Sources

Read in full text: [Campioli 2011](https://bg.copernicus.org/articles/8/2481/2011/bg-8-2481-2011.pdf) (Hesse), [Mund 2020](https://www.db-thueringen.de/servlets/MCRFileNodeServlet/dbt_derivate_00054275/NPH_NPH16408.pdf) (Hainich), [Wei 2024](https://www.dora.lib4ri.ch/wsl/dload/wsl:36174/PDF2/Wei-2024-Drought_alters_aboveground_biomass_production_efficiency-(accepted_version).pdf) (Hainich, Sorø), [Brændholt 2018](https://backend.orbit.dtu.dk/ws/files/200557775/Revision_2_Manuscript_Braendholt_et_al1.pdf) (Sorø; also quotes Wu 2013's uptake), [Legner 2013](https://www.nw-fva.de/fileadmin/nwfva/publikationen/pdf/legner_2013_low_light_acclimation_in2.pdf) (light and leaves), [Cienciala 2005](https://jfs.agriculturejournals.cz/pdfs/jfs/2005/04/02.pdf) and [Vejpustková 2015](https://jfs.agriculturejournals.cz/pdfs/jfs/2015/02/01.pdf) (felled beeches, density). Of these, the parts used were read, not every page.

Abstract or search summary only: [Bartelink 1997](https://doi.org/10.1051/forest:19970104), [Packham 2012](https://besjournals.onlinelibrary.wiley.com/doi/10.1111/j.1365-2745.2012.02017.x), [Wutzler 2008](https://doi.org/10.1139/x07-194).
