# A Norway spruce as full as a healthy one in the open: result

27 Dec 2026. Seven rows of the preset moved, and the owner accepted the look. "Proposed" below is what ships, "shipped" is the preset of 0.6.2. The first part, written on 26 Dec, says why our spruce was open and what closes it. "After the owner's yes" near the end holds what was measured and mended since: ten seeds of every distant step, twigs that leapt round their limbs, very old trees, and stubs left by a cut.

The tables of shipped and proposed trees are measured on `8625418fa` (the final leaf law, not merged yet), where no mean moved more than 3 % from its first form `e7e7f8846`; the trials of several rows are on that first form; the single-row trials on `885b5089d`, where the shipped spruce reads the same to .03. Every tree, photographed or drawn, is scaled to one height (500 px) and read by one rule:

- **sky**: the share of the crown's own outline through which background shows (outline closed over gaps of 2.5 % of the height);
- **hidden**: the share of the trunk's height that foliage covers;
- **width**: crown width over tree height.

## Photographs (R1)

| Class | Photograph | Sky | Hidden | Width |
| --- | --- | --- | --- | --- |
| 10-15 y | c175 | .31 | .92 | .55 |
| | lh6 | unread | 1.00 | .88 |
| 25-35 y | c252 | .13 | .89 | .71 |
| | siu | .13 | .99 | .85 |
| | osu right | .18 | .90 | .61 |
| | osu left, limbed up | .18 | .57 | .69 |
| | S2 | .12 | .94 | .57 |
| 50-70 y | S1 | .21 | .51 | .67 |
| | lh1 | .21 | .71 | .64 |
| | lh2 | .24 | .50 | .66 |
| | fm | .13 | .88 | .74 |
| | c290 | .09 | .93 | .62 |
| | c146 | .14 | .81 | .55 |
| | c84 | .16 | .49 | .55 |

Limits: only the Linda Hall trees are dated (lh1 and lh2 planted 1971, lh6 2009); the other ages are judged from size. The youngest class rests on two trees: c175's sky may be overstated by its thin top, and its file is titled silver fir although its cones hang as a spruce's do; lh6 has no sky behind it, and its page's picture carries another tree's number. The trunk was read by eye in the photographs and by colour in ours; checked on ours, the colour reading is close to the eye or a little kind to us.

Sources, Wikimedia Commons: c175 `Sapin_blanc_FR_2012.jpg` (JLPC, CC BY-SA 3.0); c252 `Picea_abies1.JPG` (Qgroom, CC BY-SA 3.0); S2 `Picea_abies_Beskid_Żywiecki.JPG` (Crusier, CC BY-SA 3.0); S1 `Abete_rosso_1.jpg` (Fraxinus~itwiki, CC BY-SA 3.0); c290 `Kuusk_Keila-Paldiski_rdt_ääres.jpg` (Ivar Leidus, CC BY-SA 3.0 ee); c146 `Smrek_obyčajný_v_Dolnom_Kubíne` (Oto Zapletal, CC BY-SA 4.0); c84 `Picea_abies_in_Araches-la-Frasse_(1).jpg` (Tournasol7, CC BY 4.0). Kept out of the repository, licence not stated: Linda Hall arboretum trees 48-1-1, 48-1-2, 48-1-6 (lh1, lh2, lh6), SIU arboretum (siu), Oregon State landscape plants (osu), Franklin & Marshall arboretum (fm).

Published figures:

- needles last 6.4 to 7.2 years at age 18 (Polish common garden, abstract only), 5 or more (SLU), 3 to 4 (UConn); our row says 6;
- 6 to 7 branches a whorl (Apostol & Budeanu 2019, Forests 10:395);
- 40 to 60 ft tall by 25 to 30 ft wide in the open (Purdue, SIU, F&M), so a width near .5 to .6;
- up to 75 ft, 23 m, in 50 years (Iowa State Extension); 30 to 60 cm a year (Iowa state nursery);
- the crown is .91 to .94 of the height in the open (Vospernik et al. 2010, PMC2987550);
- in a stand, 77 m² of leaf (17 to 141) at 43 years and a 25 cm trunk, 114 m² (46 to 210) at 78 years and 38 cm (Laubhann et al. 2010, PMC2954308).

Not found: shoots a year between whorls, and a dated height curve for open trees.

## Ours, ten seeds, two views (R2)

Mean, and the range of the seeds. **Proposed** (second proposal, after the host's answer of 26 Dec): `apicalControl` .75 to .70, `shootMaxM` 1.02 to 1.3, `basalBudRelease` 0 to .8, `whorlStrength` .5 to .8, `twigReachM` .62 to .42, `twigRadialScale` .87 to .6, `branchReadiness` 10.5 to 13.

| Age |  | Sky | Hidden | Width | Height m | Shoots placed |
| --- | --- | --- | --- | --- | --- | --- |
| 12 | photographs | .31 | .92-1.00 | .55-.88 |  |  |
|  | shipped | .34 (.30-.39) | .75 (.63-.87) | .58 (.46-.76) | 4.3 | 2,405 |
|  | proposed | .24 (.21-.28) | .86 (.71-.97) | .81 (.63-.97) | 4.6 | 9,985 |
| 30 | photographs | .12-.18 | .57-.99 | .57-.85 |  |  |
|  | shipped | .29 (.24-.36) | .64 (.43-.86) | .58 (.47-.74) | 13.9 | 30,537 |
|  | proposed | .21 (.18-.24) | .87 (.78-.93) | .68 (.55-.84) | 12.5 | 77,660 |
| 60 | photographs | .09-.24 | .49-.93 | .55-.74 |  |  |
|  | shipped | .24 (.20-.30) | .67 (.58-.77) | .35 (.26-.48) | 30.3 | 139,421 |
|  | proposed | .20 (.18-.22) | .86 (.79-.92) | .50 (.37-.77) | 24.4 | 242,083 |

The trunk is .80 m thick at 60 years (shipped .75).

## Cost of the proposed tree

Ten seeds, mean and range, single runs beside other work. The steps are those of `steps: true`, down to groups of 20 cm.

| Age | | All steps, triangles | Bytes MB | Peak memory MB | Build s |
| --- | --- | --- | --- | --- | --- |
| 12 | shipped | 10.4k (10-12) | .4 | 16 | .2 |
| | proposed | 16.6k (14-19), 60 % more | .7 | 20 | .2 |
| 30 | shipped | 97k (85-112) | 4.2 | 57 | .6 |
| | proposed | 114k (86-137), 18 % more | 4.9 | 83 | 1.1 |
| 60 | shipped | 364k (304-410) | 15.4 | 221 | 2.9 |
| | proposed | 373k (289-444), 3 % more | 15.6 | 267 | 4.3 |

At 12 years that is above the spec's quarter; the host accepted it, because that leaf is what clothes the smallest tree. The finest tree, every needle drawn, was 5.7, 71.5 and 326.8 million triangles shipped and 16.0, 124.6 and 391.0 proposed, on `e7e7f8846`.

## In the distance (R4)

The proposed rows on the final law, the preset's own seed; the shipped rows were read on `e7e7f8846`.

**Our own forest**, cover against the tree with every leaf and twig drawn, near and far way, two suns (the test of `far_cover.rs` run at three ages; promise .95 to 1.05):

| Age | 25 m | 50 m | 100 m | 200 m |
| --- | --- | --- | --- | --- |
| 12 | 1.00 | 1.02 | .99-1.00 | .99-1.01 |
| 30 | .99 | 1.01 | .99 | 1.00 |
| 60 | .99-1.00 | 1.01 | 1.01 | .99 |

Light is inside the test's bar everywhere, at its edge (.80) at 12 years from 50 m against the sun.

**Three.js steps**, WebGL on an RTX 3080 (`three-steps.mjs`), at 9, 12, 30 and 60 years: cover 99.0 to 100.3 %, from one side never under 96.8 %, outline within two pixels. With the sun behind the camera two steps are brighter than the 110 % allowed:

| Step | Seen from | Proposed | Shipped |
| --- | --- | --- | --- |
| 30 years, groups of 7 cm | 18 m | 112.2 % | no such step |
| 60 years, groups of 2.3 m | 566 m | 111.3 % | 104.8 % |

The first lies in the exception `packages/three/README.md` names for a spruce's finest steps (10 to 13 %). The second is new. The shipped spruce passes the bar once as well: 111.0 % at 30 years in groups of 10 cm, where the proposed one reads 109.4 %.

On WebGPU, the same ages: cover 98.9 to 100.2 %, from one side never under 96.7 %. The step at 60 years reads 108.3 % there and passes. Two are just past the bar: 110.1 % with the sun at 30 years in groups of 7 cm, and 89.6 % against the sun (90 % allowed) at 12 years in groups of 40 cm, from 100 m.

At 25 and 40 years down to 7 cm, both renderers: cover 99.0 to 100.3 %, outline within two pixels. Past the bar with the sun: groups of 7 cm (110.6 to 112.8 %), and at 40 years groups of 1.60 m from 400 m, 113.4 % on WebGL and 111.1 % on WebGPU. The steps of 25 years that were too dark against the sun on WebGPU (87 to 89 % allowed until now) read 93.6 to 96.9 % and need no exception.

**The bright far steps are not one tree's.** With the sun, WebGL, four seeds (the preset's own, 42, and 43 to 45), both sets of rows on the final law:

| Step | Shipped | Proposed |
| --- | --- | --- |
| 40 years, 1.60 m, from 400 m | 105.3, 106.2, 102.6, 108.8 (mean 105.7) | 113.4, 109.2, 109.7, 111.0 (mean 110.8) |
| 60 years, 2.26 m, from 566 m | 105.6, 113.7, 105.4, 108.7 (mean 108.4) | 111.3, 110.7, 112.8, 106.5 (mean 110.3) |

So the shipped spruce passes the bar there too, on another seed. The fuller one is 2 to 5 points brighter. Both were measured again on ten seeds once the coarser steps for games had merged, below.

**Triangles of the preset's own seed**, all steps together. It costs more than the mean of the ten above:

| Age | Finest step | Shipped | Proposed | More |
| --- | --- | --- | --- | --- |
| 12 | 20 cm | 11.3k | 20.0k | 77 % |
| 30 | 20 cm | 112k | 140k | 24 % |
| 30 | 10 cm | 336k | 455k | 36 % |
| 60 | 20 cm | 415k | 441k | 6 % |

**Each step**, leaves + wood, mean of ten seeds (the preset's own and the nine after it), 0.6.2 against this branch. A coarsest step some seeds do not have says how many do:

| Age | Step | Shipped | Proposed | Preset's own seed |
| --- | --- | --- | --- | --- |
| 12 | 1.60 m | 80+14 (6 trees) | 125+30 (9 trees) | 78+12 to 170+30 |
| 12 | 1.13 m | 170+31 | 263+61 | 188+36 to 326+78 |
| 12 | 0.80 m | 336+73 | 533+131 | 364+72 to 690+156 |
| 12 | 0.57 m | 669+157 | 987+463 | 708+198 to 988+1,080 |
| 12 | 0.40 m | 909+1,101 | 1,508+1,702 | 950+1,230 to 1,892+2,156 |
| 12 | 0.28 m | 1,747+2,124 | 2,897+1,865 | 1,944+2,300 to 3,740+1,292 |
| 12 | 0.20 m | 3,195+1,421 | 5,577+1,967 | 3,538+1,324 to 6,892+2,308 |
| 30 | 4.53 m | 108+20 (5 trees) | 109+24 (4 trees) | 118+18 to 120+30 |
| 30 | 3.20 m | 194+48 | 198+56 | 220+66 to 254+66 |
| 30 | 2.26 m | 428+110 | 417+118 | 536+120 to 546+144 |
| 30 | 1.60 m | 761+499 | 798+470 | 694+1,074 to 772+1,346 |
| 30 | 1.13 m | 1,198+1,843 | 1,231+2,081 | 1,458+2,048 to 1,610+2,528 |
| 30 | 0.80 m | 2,320+1,377 | 2,435+1,306 | 2,842+1,320 to 3,210+1,560 |
| 30 | 0.57 m | 4,414+2,235 | 4,837+2,476 | 5,378+2,566 to 6,260+3,026 |
| 30 | 0.40 m | 8,316+4,275 | 9,305+4,838 | 10,254+4,926 to 12,234+5,852 |
| 30 | 0.28 m | 15,488+8,375 | 17,953+9,324 | 19,096+9,680 to 23,616+11,488 |
| 30 | 0.20 m | 28,184+15,196 | 34,270+17,050 | 34,182+17,416 to 45,146+21,162 |
| 60 | 9.05 m | 60+14 (7 trees) | 67+15 (4 trees) | 64+18 to 72+18 |
| 60 | 6.40 m | 139+31 | 138+39 | 176+36 to 166+48 |
| 60 | 4.53 m | 305+83 | 301+88 | 366+96 to 374+108 |
| 60 | 3.20 m | 564+587 | 606+427 | 556+1,286 to 560+1,292 |
| 60 | 2.26 m | 973+2,017 | 953+2,029 | 1,244+2,258 to 1,170+2,608 |
| 60 | 1.60 m | 1,933+1,276 | 1,850+1,360 | 2,390+1,470 to 2,358+1,542 |
| 60 | 1.13 m | 3,870+2,307 | 3,674+2,438 | 4,878+2,714 to 4,736+2,978 |
| 60 | 0.80 m | 7,471+4,454 | 7,236+4,662 | 9,456+5,310 to 9,376+5,460 |
| 60 | 0.57 m | 14,404+8,718 | 14,137+9,259 | 18,312+10,222 to 18,474+10,976 |
| 60 | 0.40 m | 27,489+17,317 | 27,605+18,081 | 35,060+20,794 to 36,118+21,658 |
| 60 | 0.28 m | 51,806+33,486 | 53,388+34,437 | 65,650+40,038 to 69,978+42,288 |
| 60 | 0.20 m | 95,560+60,687 | 103,014+61,630 | 120,056+72,802 to 135,134+75,712 |

Asked for 7 cm at 30 years, the shipped tree stops at 10 cm; the proposed one makes the 7 cm step, 315k triangles more.

The 36 % at 30 years is accepted (host, 26 Dec): the shipped tree is cheaper because a quarter of its leaf is not drawn, and the 7 cm step is built only when asked for.

**Between those ages it costs more than a quarter too.** All steps to 20 cm, ten seeds:

| Age | Leaf not drawn, shipped / proposed | Triangles, shipped | Proposed | More | Preset's own seed |
| --- | --- | --- | --- | --- | --- |
| 20 | 23 / 4 % | 38k | 51k | 34 % | 42k to 64k, 52 % |
| 25 | 29 / 4 % | 63k | 80k | 27 % | 70k to 98k, 40 % |
| 40 | 18 / 0 % | 180k | 192k | 7 % | 206k to 229k, 11 % |

**On a web page**, one tree's `ThreeForest` with its outputs let go, the preset's own seed, headless Chromium after a collection. The reading lies 7 to 10 MB above the README's for the shipped rows (30, 100 and 200 where it says 23, 93 and 190), so 7 is taken off:

| | 25 y | 40 y | 60 y |
| --- | --- | --- | --- |
| `finest` 0.07, shipped, as the README had it | 23 MB | 93 MB | 190 MB |
| `finest` 0.07, proposed | 51 | 123 | 232 |
| `finest` 0.2, shipped, as the README had it | 15 | 45 | 93 |
| `finest` 0.2, proposed | 24 | 59 | 111 |
| every needle drawn, million triangles, shipped / proposed | 54 / 108 | 190 / 257 | 384 / 447 |

At 25 years it doubles: the new tree also makes the 7 cm step, 222k triangles, which the shipped one does not reach. The README recommends `finest: 0.07`. A shoot at its finest is 1,600 triangles, before 2,336. The README's forest of 11 models is under "After the owner's yes".

## The causes

**1. Leaf the tree grew is never drawn.** The grower gives a 30-year spruce 250 to 290 m² of leaf and shades the crown with all of it. The packer then seats that leaf as needle shoots of one length, and a shoot goes only where a twig is long enough (`allocate_conifer_spans`). What finds no twig is dropped and nothing says so. Ten seeds:

| | Shoot length | 12 y | 30 y | 60 y |
| --- | --- | --- | --- | --- |
| Leaf not drawn, shipped | 15.8 cm | 5.3 % (0-15.8) | 26.9 % (11.0-39.0) | 4.6 % (0-15.3) |
| Leaf not drawn, proposed | 10.8 cm | 1.2 % (0-5.9) | 2.7 % (0-9.4) | 0 % |
| Leaf grown, shipped, m² | | 16 | 266 | 935 |
| Leaf grown, proposed, m² | | 43 | 342 | 1,037 |

`twigReachM` alone sets the shoot's length; `shootMaxM` does not enter. It has a best value, not a direction. With the other proposed rows, seeds 1, 2, 5 and 9 leave undrawn at 12 / 30 / 60 years: reach .25, 50 / 50 / 39 %; .42, 2 / 5 / 0 %; .52 and .62, nothing. At .33 (ten seeds) it is 24 / 25 / 7 %. Shorter shoots need more length of twig than the tree has; longer ones are fewer and leave more sky (.52: .28/.24/.23 against .25/.21/.20). It moves no height.

**2. Side limbs are held back too hard.** `apicalControl` .75 keeps limbs short against the leader. At 60 years the tree is a column .35 as wide as tall; the photographs are .55 to .74.

**3. Limbs are gathered too loosely in whorls** (`whorlStrength`), and **twigs near the trunk are kept too short** (`twigRadialScale`): sky between the tiers, and the trunk in view.

Needle years, shade death, crown clearing and droop are not the cause. More side shoots a year (`branchReadiness`) fills the crown and costs height.

## One change at a time

Seeds 1, 2, 5 and 9, one view. Each cell: sky / hidden / width.

| Change | 12 y | 30 y | 60 y |
| --- | --- | --- | --- |
| shipped | .36/.77/.55 | .30/.65/.61 | .24/.67/.37 |
| needle years 3 | .40/.75/.49 | .34/.59/.52 | .32/.52/.40 |
| needle years 9 | .36/.78/.55 | .29/.64/.61 | .23/.72/.36 |
| shade death .06 | .35/.82/.60 | .28/.65/.56 | .20/.72/.31 |
| shade death .24 | .37/.74/.49 | .31/.86/.50 | .29/.68/.43 |
| light extinction .3 | .34/.80/.57 | .28/.73/.59 | .21/.77/.33 |
| light extinction .7 | .36/.79/.55 | .30/.61/.55 | .27/.61/.39 |
| `branchReadiness` 5 | .42/.69/.49 | .37/.43/.53 | .30/.59/.31 |
| `branchReadiness` 20 | .31/.84/.58 | .27/.82/.59 | .24/.72/.44 |
| `whorlStrength` 1 | .32/.81/.60 | .26/.81/.52 | .21/.80/.33 |
| `apicalControl` .5 | .26/.81/.73 | .23/.89/.95 | .21/.69/.99 |
| `apicalControl` .65 | .30/.82/.64 | .26/.74/.75 | .22/.68/.71 |
| `apicalControl` .9 | .46/.71/.25 | .39/.70/.16 | .34/.74/.15 |
| `paStepBranch` .07 | .27/.81/.70 | .24/.85/.86 | .23/.73/.63 |
| `paStepBranch` .27 | .45/.65/.33 | .39/.70/.24 | .35/.72/.20 |
| `budStockPerM` 120 | .34/.85/.55 | .28/.68/.61 | .23/.71/.38 |
| `twigReachM` .31 | .37/.57/.42 | .36/.46/.56 | .32/.44/.36 |
| `twigReachM` 1.24 | .38/.67/.80 | .30/.60/.70 | .30/.79/.41 |
| `twigRadialScale` 0 | .36/.83/.54 | .29/.87/.60 | .24/.93/.37 |
| needles 45 mm | .32/.81/.56 | .29/.70/.61 | .21/.73/.38 |
| `fineShootLeafM2` .005 | .40/.67/.53 | .31/.78/.56 | .26/.79/.32 |
| `fineShootLeafM2` .02 | .37/.73/.56 | .33/.50/.57 | .31/.41/.43 |
| `boughUpturn` 0 | .35/.81/.52 | .27/.79/.48 | .21/.79/.28 |
| droop 0 | .38/.56/.59 | .31/.50/.67 | .26/.65/.41 |
| droop 2.5 | .38/.73/.62 | .30/.57/.66 | .24/.68/.39 |

Nothing or next to nothing: `crownClearStrength` 0, `budDecayRate`, `acrotonyStart`, `insertionRad`, `internodeLength`, `forwardLean`. No single row reaches the photographs.

Combinations, on `e7e7f8846` except the first, with the mean height of ten seeds at 60 years:

| Combination | 12 y | 30 y | 60 y | Height |
| --- | --- | --- | --- | --- |
| `apicalControl` .65, `branchReadiness` 18, `whorlStrength` .8, `twigReachM` .45 | .22/.79/.58 | .20/.82/.70 | .18/.72/.62 | 16.4 m |
| first proposal | .26/.76/.59 | .21/.82/.68 | .19/.79/.64 | 19.8 m |
| first proposal, `twigForkProb` 1, `budStockPerM` 120 | .24/.78/.59 | .20/.88/.68 | .18/.81/.64 | 19.8 m |
| that, with `apicalControl` .69 | .25/.75/.56 | .20/.90/.63 | .19/.82/.50 | 22.0 m |

The third and fourth draw about a fifth more shoots at 30 years than the first proposal. The first proposal was `apicalControl` .66, `whorlStrength` .8, `twigReachM` .42, `twigRadialScale` .6; the host turned it down as too short.

## Pictures

Every tree at one height: photograph, then shipped and proposed for seeds 1 and 5.

![12 years](side-12.jpg)
![30 years](side-30.jpg)
![60 years](side-60.jpg)

All ten seeds, shipped above proposed, at 30 years and then at 60:

![Ten seeds](seeds.jpg)

A mixed stand of 12 to 60 years, shipped left and proposed right, from the side and from a high camera 60 and 150 m away:

![A stand](stand.jpg)

## Height against width at 60 years

Ten seeds. Width by the harness's crown width over height, which reads about .01 wider than the pictures.

| Rows | Height 30 y | Height 60 y | Width 60 y | Seeds |
| --- | --- | --- | --- | --- |
| shipped | 13.9 | 30.3 | .36 | .27-.50 |
| first proposal, `apicalControl` .66 | 9.6 | 19.8 | about .58 | .37-.98 |
| .68, shoot 1.25, release .5 | 11.2 | 22.1 | not averaged | .40-.93 |
| .69, shoot 1.2, release .8 | 11.9 | 23.2 | not averaged | .37-.84 |
| **proposed**, .70, shoot 1.3, release .8 | 12.5 | 24.4 | .51 | .38-.79 |
| .70, shoot 1.4, release .8 | 12.8 | 25.0 | not averaged | .40-.81 |

The two do not exclude each other: longer shoots (`shootMaxM`) give the length back to leader and limbs together, and the crown keeps its proportions. `apicalRelax` does not: .3 made the 60-year tree 10 m tall and 17 m wide. `heightScale` and `paAgingRate` move nothing.

## The foot at 12 years

**Cause: the first metre of trunk is one shoot, and it bears no limb.** The seedling's first year is a full `shootMaxM`, about 1 m. A whorl attaches at the shoot's upper end, so the first limb stands at 1.04 to 1.10 m and none is ever set lower. It is neither buds that die nor limbs that are shed: nothing in that metre was ever set, shed or dropped, and `crownClearFrac` 0 draws the identical tree. The trunk then grows only 5 to 20 cm a year through years 2 to 6, so the bare metre is still a quarter of the height at 12.

`basalBudRelease`, dormant in this preset, shortens the first shoot by up to 80 % and sets early buds. The first limb falls to about .93 m at .5, .53 to .62 m at .8 and .38 m at 1. That needs no grower change. With all the proposed rows the trunk hidden rises from .75 to .86.

What stays wrong is seen below (top shipped, middle release .5, bottom proposed). While the leader nearly stands still in years 2 to 6, the first limbs run on. They bend to the ground and lie there as a flat mat, a hand above the grass, with a short stump under it. Seeds 1, 3, 9 and 10 are then as wide as they are tall. A spruce of that age is a cone to the grass. Aiming the limbs higher (`lateralAngleTarget` -.35 and 0) or drooping them less does not cure it, and widens the 30-year crown to 1.1. The mat is gone at 60 years and mostly gone at 30. Its cause is in the grower: the leader's slow second to sixth year. Reported, not changed.

![Foot at 12 years](foot-12.jpg)

## Why the width spreads at 60 years

A seed moves its own `apicalControl` by a random step (log-odds, .24 a standard deviation, `engine.rs`). Two rules turn over steeply just there: the leader's share between .51 and .71 (`sinks.rs`) and its dominance between .55 and .72 (`pass2.rs`). A seed that lands low on them lets its limbs run. The shipped .75 sits above both.

| Rows | Narrowest to widest seed | Ratio |
| --- | --- | --- |
| shipped, .75 | .27-.50 | 1.85 |
| first proposal, .66 | .37-.98 | 2.6 |
| first proposal at .72 | .29-.55 | 1.9 |
| **proposed**, .70 | .38-.79 | 2.1 |

So yes, the first proposal made it worse, by moving into the ramps; .70 is close to shipped in proportion. Seed 1's two long skirts are gone.

## What the proposal does not reach

- **The mat at 12 years**, above. Sky .24 lies under the one photograph's .31, and that photograph may be overstated.
- **30 years stays a little open**: .21 against .12 to .18.
- **Width at 60 years**: the mean .50 lies under the photographs' .55 to .74, and five of ten seeds stay near .40.
- Bare inner limbs still show beside the trunk in seed 1. A limb thicker than 3.6 cm in radius bears no side shoots (`twigs.rs`, `r_frac`).

## Another conifer

The Scots pine drops leaf by the same rule and more of it: 66 to 73 % at 12 years, 65 to 68 % at 30, 52 to 64 % at 60 (four seeds, `885b5089d`). Reported, not changed.

## After the owner's yes (27 Dec)

### Every distant step on ten seeds (R4)

Seeds 42, the preset's own, to 51, at 9, 12, 25, 30, 40 and 60 years, WebGL and WebGPU, with the coarser steps for games merged. Share of what the tree itself shows, the mean of the ten; "far" are the steps wider than an eighth of the tree. No new kind of defect.

| Age | Cover, all steps | Finer steps, sun behind | Far, sun behind | Far, against the sun | Far, from above |
| --- | --- | --- | --- | --- | --- |
| 9 | 99.5-99.9 % | 104-107 % | 105-108 % | 89-92 % | 88-90 % |
| 12 | 99.2-99.7 | 102-106 | 105-111 | 91 | 89-91 |
| 25 | 99.3-100.1 | 101-108, at 10 cm 109.8, at 7 cm 112.7 | 112-115 | 92-95 | 88-91 |
| 30 | 99.3-100.2 | 101-108, at 10 cm 109.5, at 7 cm 112.4 | 112-116 | 91-95 | 87-91 |
| 40 | 99.4-100.2 | 101-108, at 1.60 m 110.3, at 7 cm 112.3 | 113-118 | 93-96 | 90 |
| 60 | 99.4-100.2 | 100-107, at 2.26 m 109.0 | 118-124 | 92-94 | 89-90 |

WebGPU reads 2 to 4 points darker in every light. At 60 years it was measured on three seeds only. The step of 2.26 m at 60 years is back inside the 110 % on the mean of ten, where the four seeds above read 110.3. These trees were drawn before the leap fix below. With it, the test's nine or ten trees at 25 years read 115.4 % in the step of 3.20 m, where this table's highest is 114.5; the other WebGL steps at 25 and 40 years stay inside their bounds. The bounds of `tests/browser/three-steps.mjs` follow this table; the host agreed each one that moved up. What is outside 10 % is too bright with the sun behind, which the open spec `a-step-s-needles-are-as-bright-as-the-tree-s-from-both` takes on.

### Twigs that leapt round their limbs

The test of cut trees found single twigs of the fuller spruce turning by up to 150 degrees in ten years. The cause was in the grower and older than these rows. A twig leans to the level side of its limb by the short way round, and that way was chosen anew every year; when the limb had turned a little, the short way flipped to the other side. Counted over 1.39 million twig-years, 2,181 of the 2,185 sharp turns were such flips: some 36 twigs of a 30-year spruce a year, 80 to 150 degrees each.

A limb now keeps, in two spare bits, which side was level when it was born, and its twigs keep turning that way; the lean also fades on a limb near plumb, which has no level side. The test `no_twig_leaps_round_its_limb` follows trees for three years, whole and cut: before, all 8 seeds failed (mean 145 degrees); now 24 of 24 pass (mean 26, worst 34.5; the bar is 45).

This moves twigs on every tree with flat sprays. The same rule serves twigs that stand in pairs. The review found a leap left there, on trees that pair their twigs only in part, as the Japanese maple does (19 %): the reference for the way round followed the limb's present slope. It now stands still for the limb's life. `a_twig_turns_with_its_limb_and_never_leaps` sweeps 20,000 twigs over slope, flank and the spread that shrinks as an evergreen limb thickens: 180 degrees at one small step before, 1.6 now. On whole maples it was rare, none on 24 trees over three years.

The geometry of the birch, oak, cherry and palm presets is byte for byte the same, that of the other eight moved. Seven of them, above before and below after, from the left: Japanese maple, beech, willow, Scots pine, the ordinary tree, Telperion, Laurelin. The outlines are the same; single twigs differ. (Bark marks sit elsewhere too: that is #419, on master.)

![Seven presets, before and after the leap fix](leap-presets.jpg)

The spruce at 30 years, seeds 1 and 42, before and after:

![30 years, before and after the leap fix](leap-30.jpg)

What stays: over ten years a few twigs still turn far, 70 to 130 degrees in the frame of a limb that itself turns, and over 24 seeds a rare one turns 40 to 61 degrees in one year where its limb passed over plumb.

### Very old trees

At 80 years seeds 1 and 2 stand 27.3 and 33.6 m high, where they stood 35.1 and 40.9 m; the test's references were measured anew. At 250 years eight seeds are some 48 m high and 7.2 to 10.0 m out from the trunk, a slender cone still, so that test's upper bound went from 8 to 10.5 m.

![250 years, before and after](old-250.jpg)

### Stubs a cut leaves

A stub should bend under the hand. On the fuller spruce 14 of 1,018 stubs over 24 seeds do not, on 9 of the 24 trees. They fork close to the foot, so they are several short pieces, and the wind solver gives them no hinge. Every other stub turns. Since #430 a chain of short pieces bends as one beam, which freed 6 of the 20 that were stiff before it. A stub that forks is not a chain, so the rest stay.

The test counts the stiff ones (at most 4 in 24) and asks more of the rest than before: 5 of 6 spruces must pass the bar outright, where it was 2 of 6. 23 of 24 do, and the last misses it by 7 %. Without the count no bound would hold: on two trees a stub turns 0.00 degrees.

### Size

The most a spruce's geometry may weigh in `organic_twigs.rs` was set by measuring the shipped tree: 286,420 points where it had 221,214, 885,541 vertices and 796,648 triangles. The new caps lie as far above (3.2 %) as the old ones did.

### The README's forest of 11 models

4,450 spruces of 3 to 60 years, 2560×1440, an RTX 3080 with nothing else on it, 27 Dec, 10:31 to 10:35. Milliseconds until the card is done, 0.6.2 against this branch; the middle of 40 frames. The new forest at 0.07 was drawn twice, and both readings are given. The old one reads within 2 ms of what the README said for 0.6.2.

| Quality | `finest` | From above | Looking across | From the ground |
| --- | --- | --- | --- | --- |
| ultra | 0.07 | 17.4 / 17.9, 17.7 | 20.8 / 20.7, 21.3 | 40.9 / 49.1, 49.3 |
| high | 0.07 | 12.8 / 13.3, 13.6 | 15.4 / 16.8, 15.7 | 31.1 / 40.2, 40.9 |
| medium | 0.07 | 10.3 / 10.5, 10.8 | 12.0 / 11.5, 12.6 | 20.5 / 25.4, 24.7 |
| low | 0.07 | 9.0 / 10.1, 9.1 | 10.3 / 10.2, 10.3 | 15.9 / 17.4, 18.5 |
| low | 0.2 | 7.6 / 8.8 | 8.6 / 9.2 | 19.1 / 22.5 |
| ultra | 0.2 | 20.0 / 19.6 | 30.1 / 29.1 | 65.9 / 86.1 |
| high, WebGPU | 0.07 | 12.4 / 12.9 | 15.3 / 14.9 | 36.6 / 49.6 |

The page holds 515 / 728 MB at 0.07 and 300 / 364 at 0.2. It is ready after 12.8 / 16.3 to 16.9 s, and 9.5 / 12.7.

Only the ground costs more. There the forest at high draws 110 million triangles where it drew 82, and 24 of the 28 million more are the leaves of trees too near for their finest step.

### Our own forest, a small wood

`a_small_wood_has_the_card_draw_no_more_than_its_ceilings` stands eight trees, two of them spruces of 15 and 20 years. Every pass went over its ceiling, the leaves' depth from the ground by nearly twice. The same build drew the wood with the old seven rows and with the new:

| | Old rows | New rows |
| --- | --- | --- |
| Needle shoots the two spruces grow | 18,970 | 65,098 |
| Limbs | 17,941 | 36,950 |
| Shoots drawn, from the ground, finest | 14,880 | 49,711 |
| Triangles a shoot, finest / as a forest begins | 246 / 43 | 125 / 31 |
| Triangles of the spruces alone, lit, finest | 3.77 M | 6.41 M |
| The card's time for the wood, ground, finest / begins | 2.78 / 1.74 ms | 4.11 / 2.33 ms |
| The same from high | 0.72 / 0.69 ms | 0.74 / 0.69 ms |

More shoots, and none drawn finer: at the finest the same share of them is drawn (78 and 76 %), as a forest begins fewer (78 and 70 %), and each by fewer triangles. At these ages the crown gains most. At 60 years it is a sixth.

The leaves' depth grew more than the lit pass because a mesh under 300 triangles is drawn twice on purpose (`HEAVY` in `batch/draw.rs`), and shorter shoots turn to those sooner. No mesh slid under that limit: the middle one has 320 triangles, before 552. So nothing was mended, and the ceilings are the new counts with the room they had before.

### A far pine

`a_far_scots_pine_is_as_full_as_the_tree_it_is` read .98998 at 100 m for a bar of .99. The shipped pine had read .9902 before twigs kept their way round their limb. Pines of 40 years with both ways of turning twigs, in one build, cover against the full tree:

| Distance, detail | Pines | Before | Now | Difference |
| --- | --- | --- | --- | --- |
| 25 m, finest / begins | 12 | .9943 / 1.0286 | .9948 / 1.0288 | +.0005 ± .0021 / +.0002 ± .0020 |
| 50 m | 12 | 1.0264 / 1.0003 | 1.0266 / .9997 | +.0001 ± .0015 / -.0006 ± .0015 |
| 100 m | 48 | 1.0075 / 1.0015 | 1.0079 / 1.0006 | +.0004 ± .0010 / -.0009 ± .0014 |
| 200 m | 36 | 1.0034 / 1.0089 | .9994 / 1.0064 | -.0040 ± .0024 / -.0024 ± .0019 |

The mean did not move. The test now asks eight pines: their mean keeps the bar of .99, and each by itself .95 to 1.05.

### A needle's mesh and the number of shoots

One millionth of the way from the spruce to eight of the other species, its leaf count falls by 4 % (the Scots pine's needle has fewer sections and changes nothing; the palm's count is a larger step of its own). One row does it: `/element/axialSegments` goes from 5 to 6 at once, being a whole number. A tree's shoots are its leaf area over one needle's area, and that area is read off the mesh, which five sections cut 4 % smaller. The old spruce had the step too, hidden by the leaf it did not draw. `apps/studio/tree-space-walk.test.ts` lists it beside the same kind of step in other species. Not mended here: a leaf's area should come from its outline, so that how finely it is drawn never changes how many a tree carries. That touches every tree, and is the spec `a-leaf-s-area-comes-from-its-outline-not-from-its-mesh`.
