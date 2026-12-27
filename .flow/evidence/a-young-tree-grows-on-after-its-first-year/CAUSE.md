# Why a young spruce lies on the ground, and what stands it up (R1 to R3)

27 Dec 2026, measured on `2fcdedcdb`. The instrument and the trial are on the branch `a-young-tree-grows-on-after-its-first-year-trial`; RESULT.md says what was built since. Heights are those at the start of the year. "Share" is each group's part of the year's growth by its own cost estimate.

## R1: the spruce, year by year, seed 1

| Year | Height m | First limb m | Leaf m² | Light at tip | Earned g C | Reserve g C | Upkeep g C | Renewal g C | Left to grow g C | Leader could grow m | Leader grew m | Leader's share | Limbs' share | Leaf on old wood | Longest first-order limb grew m |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 0.48 | none | 0.03 | 0.99 | 12 | 50 | 2.7 | 0.0 | 59 | 1.44 | 0.13 | 94 % | 0 % | 6 % | 0.00 |
| 2 | 0.61 | 0.56 | 0.17 | 0.96 | 72 | 1.1 | 16 | 0.0 | 56 | 1.33 | 0.09 | 70 % | 23 % | 7 % | 0.04 |
| 3 | 0.72 | 0.56 | 0.33 | 0.93 | 139 | 1.9 | 32 | 0.0 | 109 | 1.24 | 0.13 | 54 % | 40 % | 6 % | 0.08 |
| 4 | 0.84 | 0.56 | 0.66 | 0.89 | 271 | 1.0 | 62 | 0.0 | 209 | 1.18 | 0.19 | 40 % | 54 % | 7 % | 0.14 |
| 5 | 1.05 | 0.56 | 1.27 | 0.84 | 515 | 1.0 | 121 | 0.0 | 395 | 1.22 | 0.22 | 34 % | 59 % | 7 % | 0.16 |
| 6 | 1.26 | 0.55 | 2.41 | 0.81 | 937 | 6.5 | 229 | 7.3 | 706 | 1.20 | 0.30 | 25 % | 68 % | 7 % | 0.24 |
| 7 | 1.54 | 0.49 | 4.39 | 0.88 | 1587 | 4.7 | 418 | 33 | 1142 | 1.35 | 0.37 | 20 % | 72 % | 8 % | 0.29 |
| 8 | 1.96 | 0.40 | 7.41 | 0.88 | 2476 | 3.8 | 707 | 29 | 1744 | 1.31 | 0.41 | 15 % | 75 % | 10 % | 0.32 |
| 9 | 2.36 | 0.29 | 11.62 | 0.86 | 3645 | 11 | 1111 | 71 | 2474 | 1.26 | 0.40 | 12 % | 77 % | 11 % | 0.31 |
| 10 | 2.79 | 0.26 | 17.16 | 0.82 | 5119 | 29 | 1644 | 115 | 3388 | 1.28 | 0.39 | 9 % | 80 % | 11 % | 0.32 |
| 11 | 3.25 | 0.26 | 24.23 | 0.80 | 6974 | 15 | 2329 | 196 | 4463 | 1.30 | 0.39 | 8 % | 81 % | 11 % | 0.32 |
| 12 | 3.58 | 0.26 | 32.79 | 0.82 | 9186 | 58 | 3164 | 319 | 5762 | 1.29 | 0.40 | 6 % | 82 % | 12 % | 0.33 |

**Neither light nor length holds the leader back; the tree's size does.** The leader has light (.80 to .99) and could grow 1.2 to 1.4 m. It gets 9 to 30 cm in years 2 to 6 because the whole tree earns only 0.07 to 0.9 kg of carbon: it starts with 0.03 m² of leaf and about doubles it every year. Real spruces of that size are as slow (sources below). What is wrong is around it:

1. **The seedling is given what it never grew.** `GrowthSession::begin` makes the first shoot as long as a grown tree's year (`shoot_max_m`, shortened by `basalBudRelease`; .48 m here) and hands over 50 g of carbon from the seed (`seed_init_nsc`), 84 % of what year 1 has to grow with. A whorl sits at a shoot's end, so that first shoot is a bare stem.
2. **The lowest limbs run almost as fast as the leader**: .29 against .37 m in year 7, .33 against .40 m in year 12. A shoot's share goes with the square of its vigour, and all tips draw on one pool. From year 4 the limbs together take more than the leader; in year 12 they take 82 % and it takes 6 %.
3. **A two-year-old limb already hangs like an old spruce's.** `lateralAngleTarget` -.75 aims it 43 degrees below level and `twigDroop` 5 hangs its twigs, from the first year. The lowest limbs meet the ground and lie flat. That is the mat.

**The hidden calendar rules are not the cause.** The grower of `trees-lose-their-hidden-waves-and-walls` (`ac7fc694a`), given this preset's rows, grows seed 1 to 1.30 m by the start of year 6 (here 1.26) and seed 9 to 1.39 m (1.40). Its seed-1 leader grows 9, 14, 20, 24 and 31 cm in years 2 to 6, against 9, 13, 19, 22 and 30.

## R2: the shipped trees, seed 1

| Tree | First shoot m | First limb m | Leaf in year 1 m² | Leader grew in years 1 to 7, cm | It could have in year 2, cm | Height at start of year 12 m | First shoot under A m | First limb under A m | Height at start of year 12 under A m |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| date-palm | 0.52 | none | 8.43 | 6, 19, 51, 50, 50, 50, 49 | 51 | 5.2 | 0.52 | none | 5.2 |
| european-beech | 0.69 | 0.84 | 0.03 | 8, 9, 16, 22, 25, 24, 24 | 69 | 2.6 | 0.03 | 0.21 | 2.3 |
| japanese-maple | 0.56 | 0.25 | 0.07 | 16, 11, 13, 17, 22, 22, 24 | 58 | 2.4 | 0.11 | 0.05 | 2.1 |
| laurelin | 0.62 | 0.86 | 0.18 | 11, 16, 26, 34, 36, 38, 40 | 63 | 4.1 | 0.10 | 0.50 | 4.0 |
| norway-spruce | 0.48 | 0.56 | 0.03 | 13, 9, 13, 19, 22, 30, 37 | 133 | 3.6 | 0.06 | 0.11 | 3.0 |
| ordinary | 0.70 | 0.89 | 0.12 | 11, 10, 18, 29, 39, 46, 59 | 70 | 4.8 | 0.10 | 0.37 | 4.1 |
| oregon-white-oak | 1.23 | 1.34 | 0.13 | 6, 5, 14, 21, 39, 46, 60 | 123 | 4.4 | 0.10 | 0.53 | 4.6 |
| scots-pine | 0.70 | 0.79 | 0.02 | 11, 7, 8, 9, 11, 14, 18 | 70 | 2.4 | 0.06 | 0.11 | 2.0 |
| silver-birch | 1.31 | 1.43 | 0.06 | 7, 6, 9, 15, 23, 38, 54 | 131 | 4.9 | 0.09 | 0.22 | 4.4 |
| telperion | 0.47 | 0.80 | 0.15 | 16, 23, 29, 33, 33, 30, 27 | 47 | 3.5 | 0.10 | 0.45 | 3.3 |
| weeping-willow | 1.28 | 1.39 | 0.10 | 7, 6, 8, 14, 23, 28, 41 | 128 | 4.3 | 0.11 | 0.41 | 4.0 |
| yoshino-cherry | 0.97 | 1.10 | 0.10 | 8, 6, 9, 15, 23, 26, 29 | 98 | 3.2 | 0.10 | 0.37 | 2.3 |

All but the date palm share the first cause: a first shoot of .5 to 1.3 m on a plant with .02 to .2 m² of leaf, and a slow leader after it. The palm starts with 8.4 m² of leaf and is not touched. The third cause was looked at only on the spruce.

## R3: the proposal

**A. A seedling starts as a seedling. Growth law, every tree.** The first shoot is as long as the seed's leaves dress it, by the measure every later shoot is already born with (`birth_n_init` read backwards), and never longer than a year's shoot; the 50 g gift goes. No new number: the length follows from the leaf a species has. The spruce starts at 6 cm. Reason: a seedling lives on its small seed at first and then on what its own leaves earn.

**B. The leader is stronger while the tree is young. Three spruce rows, no new law.** `apicalControl` .7 to .8, `apicalRelax` to .1333 and `apicalRelaxHeightM` to 16: control starts at .8 and has eased to today's .7 at 16 m. The rule exists for this and the spruce does not use it. A flat .8 instead makes a column (.47 as wide as tall at 40 years, four seeds).

**C. Limbs rise while the tree is young. Growth law, one new row, 0 for every other tree.** A young tree's limbs keep the way they left the trunk (`insertionRad`) and take on the species' own aim and droop as the tree nears the height of B. The trial's share is .6, set by eye: at 1 the tree becomes a vase with a bare foot. Reason: in the photographs of young spruces the limbs rise near the top and lie level at the foot. No written source was found that hanging comes with age; the photographs carry this part alone.

A alone leaves the mat, A with B makes it smaller, all three remove it on seeds 1, 5 and 9 at 12 and 20 years.

The trial with all three, seed 1:

| Year | Height m | First limb m | Leaf m² | Light at tip | Earned g C | Reserve g C | Upkeep g C | Renewal g C | Left to grow g C | Leader could grow m | Leader grew m | Leader's share | Limbs' share | Leaf on old wood | Longest first-order limb grew m |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 0.06 | none | 0.03 | 0.99 | 12 | 0.0 | 2.7 | 0.0 | 9.3 | 1.44 | 0.07 | 99 % | 0 % | 1 % | 0.00 |
| 2 | 0.14 | 0.12 | 0.07 | 0.98 | 28 | 0.0 | 6.2 | 0.0 | 22 | 1.33 | 0.09 | 98 % | 0 % | 2 % | 0.00 |
| 3 | 0.24 | 0.12 | 0.15 | 0.96 | 64 | 0.1 | 14 | 0.0 | 50 | 1.24 | 0.15 | 80 % | 16 % | 4 % | 0.06 |
| 4 | 0.37 | 0.12 | 0.33 | 0.93 | 139 | 0.5 | 31 | 0.0 | 108 | 1.18 | 0.23 | 63 % | 30 % | 7 % | 0.12 |
| 5 | 0.61 | 0.12 | 0.70 | 0.88 | 290 | 1.6 | 66 | 0.0 | 225 | 1.21 | 0.27 | 51 % | 41 % | 8 % | 0.15 |
| 6 | 0.89 | 0.12 | 1.42 | 0.86 | 570 | 4.5 | 134 | 6.5 | 434 | 1.19 | 0.39 | 33 % | 56 % | 11 % | 0.22 |
| 7 | 1.25 | 0.12 | 2.68 | 0.86 | 1032 | 3.3 | 254 | 6.6 | 775 | 1.34 | 0.50 | 27 % | 60 % | 13 % | 0.28 |
| 8 | 1.79 | 0.12 | 4.68 | 0.89 | 1707 | 1.7 | 446 | 13 | 1250 | 1.29 | 0.54 | 26 % | 58 % | 16 % | 0.31 |
| 9 | 2.36 | 0.12 | 7.48 | 0.86 | 2605 | 3.0 | 715 | 33 | 1860 | 1.24 | 0.52 | 22 % | 62 % | 17 % | 0.30 |
| 10 | 2.88 | 0.12 | 11.20 | 0.82 | 3767 | 5.1 | 1077 | 55 | 2640 | 1.26 | 0.52 | 14 % | 68 % | 18 % | 0.31 |
| 11 | 3.47 | 0.12 | 15.95 | 0.81 | 5219 | 4.9 | 1541 | 105 | 3578 | 1.28 | 0.51 | 12 % | 69 % | 18 % | 0.31 |
| 12 | 3.94 | 0.12 | 21.90 | 0.80 | 6999 | 34 | 2126 | 214 | 4694 | 1.27 | 0.51 | 10 % | 71 % | 19 % | 0.32 |

### The spruce, ten seeds, today to trial

| Tree | Age | Height m | Width m | Leaf m² |
| --- | --- | --- | --- | --- |
| norway-spruce | 6 | 2.0 to 1.7 (-15.5 %) | 1.8 to 1.5 (-18.0 %) | 4.4 to 2.5 (-43.8 %) |
| norway-spruce | 12 | 4.6 to 4.9 (+7.1 %) | 3.8 to 3.2 (-14.8 %) | 43.2 to 26.1 (-39.7 %) |
| norway-spruce | 20 | 8.3 to 9.0 (+8.2 %) | 5.9 to 6.3 (+6.6 %) | 154.7 to 128.5 (-17.0 %) |
| norway-spruce | 40 | 16.5 to 17.5 (+5.8 %) | 10.2 to 11.0 (+8.0 %) | 568.4 to 715.2 (+25.8 %) |
| norway-spruce | 60 | 24.4 to 25.8 (+5.5 %) | 11.8 to 12.4 (+5.2 %) | 1036.4 to 1246.9 (+20.3 %) |

Width over height at 12 years, mean of ten: .84 today, .67 (.49 to .85) in the trial; photographs .55 to .88.

### The trees at their preset ages under A alone, ten seeds

| Tree | Age | Height m | Width m | Leaf m² |
| --- | --- | --- | --- | --- |
| date-palm | 40 | 21.1 to 21.1 (-0.0 %) | 14.2 to 14.2 (+0.0 %) | 118.0 to 118.0 (+0.0 %) |
| european-beech | 40 | 12.8 to 13.1 (+2.1 %) | 10.4 to 10.7 (+3.2 %) | 325.7 to 348.1 (+6.9 %) |
| japanese-maple | 48 | 5.7 to 5.8 (+1.3 %) | 6.3 to 7.1 (+12.3 %) | 153.4 to 185.3 (+20.8 %) |
| laurelin | 80 | 30.8 to 31.5 (+2.4 %) | 30.2 to 30.6 (+1.5 %) | 663.5 to 667.4 (+0.6 %) |
| norway-spruce | 12 | 4.6 to 4.0 (-13.2 %) | 3.8 to 3.7 (-1.9 %) | 43.2 to 36.5 (-15.4 %) |
| norway-spruce | 40 | 16.5 to 16.4 (-0.5 %) | 10.2 to 10.4 (+1.7 %) | 568.4 to 571.9 (+0.6 %) |
| ordinary | 40 | 13.4 to 13.8 (+3.2 %) | 9.6 to 10.9 (+13.2 %) | 137.7 to 159.0 (+15.5 %) |
| oregon-white-oak | 40 | 10.6 to 11.1 (+4.2 %) | 9.1 to 10.2 (+11.6 %) | 150.7 to 192.3 (+27.6 %) |
| scots-pine | 76 | 13.2 to 13.1 (-0.4 %) | 9.9 to 9.7 (-2.3 %) | 196.5 to 191.7 (-2.4 %) |
| silver-birch | 40 | 15.6 to 16.3 (+4.4 %) | 10.6 to 12.0 (+13.3 %) | 187.2 to 247.6 (+32.3 %) |
| telperion | 82 | 36.7 to 37.0 (+0.7 %) | 35.0 to 35.8 (+2.2 %) | 647.7 to 668.0 (+3.1 %) |
| weeping-willow | 51 | 10.9 to 11.5 (+5.3 %) | 10.4 to 12.2 (+17.3 %) | 232.0 to 311.6 (+34.3 %) |
| yoshino-cherry | 40 | 7.3 to 7.4 (+2.6 %) | 7.8 to 8.8 (+13.7 %) | 93.4 to 112.6 (+20.5 %) |

Maple, Ordinary, oak, birch, willow and cherry pass R5's 5 % in both width and leaf; beech passes it in leaf. On all of these but the maple the lowest fork stands .7 to 1.4 m lower.

## Sources

- Fabrika et al. 2019, BioResources 14(1) 908-921, doi 10.15376/biores.14.1.908-921: Norway spruces of a natural stand in Slovakia. The 14 aged 7 to 12 (counted from 3 cm height) were .57 to 2.54 m tall; the best were 1.82 m at 9 and 2.54 m at 12, and the best leaders grew 34 to 62 cm a year. Branches stood 40 to 70 degrees from the shoot that bore them.
- Kolström 1991, Silva Fennica 25(2) 5445, doi 10.14214/sf.a15599: sown spruce averaged 35 cm after eight growing seasons, planted ones 68 to 131 cm.
- Hökkä and Mäkelä 2014, Silva Fennica 48(5) 1192: planted spruce in central Finland grows 10 to 11 cm a year in its first four years (citing Saksa 2011); 1.1 m at an average 9.2 years after planting.
- First year: only seed merchants give a height, 2 to 10 cm. That is a weak source.

**So a first shoot of about 1 m is wrong**: sown spruce is a third of that after eight summers. The trial stands at .06, .14, .24, .37, .61 and .89 m at the start of its first six years, 1.8 m at the start of year 8 and 3.9 m at that of year 12. That is taller than all three sources, which are a natural stand and the north. No dated heights of an open-grown spruce were found.

Photographs, Wikimedia Commons, not kept here: `Taimikkoa Etelä-Suomessa.jpg` (M. Porcius Cato), `Sapin blanc FR 2012.jpg` (JLPC), `Picea abies1.JPG` (Qgroom), all CC BY-SA 3.0. Only the first gives an age (about five years).

## Questions for the host

1. A for every tree: are the broadleaves that pass 5 % shown to the owner (R5), or refitted?
2. C goes by the tree's height. In the photographs it goes by the limb, since young limbs high in the same tree rise more. The limb's own age is truer, and would also change the 40-year tree. Which?
3. B changes the fuller spruce's `apicalControl`, which the spec leaves alone unless the change makes a row pointless. Allowed?

## What the trial does not reach

- The top ends in a blunt stub with twigs leaning to one side, today and in the trial; a real leader stands straight above its last whorl.
- Trunk still shows at about 1 m, most on seed 1. The hidden share (R4) was not measured.
- At 12 years it has 40 % less leaf than today, and it looks thinner than the photographs.
- At 40 years the spruce is 6 % taller, 8 % wider and has 26 % more leaf, past R5's 5 %. Triangles and build time were not measured.
- Under A `basalBudRelease` hardly shortens the first shoot any more; it still wakes buds.
- The mat was judged by eye, on three seeds and one side.
- The trial reads its share from an environment variable, and no test suite, guard or pin was run on it.
