# Why our Norway spruce is open, and what closes it (R1, R2)

26 Dec 2026. Shipped and proposed trees are measured on `e7e7f8846` (the new leaf law with its shedding of limbs, not merged yet); the single-row trials on `885b5089d`, where the shipped spruce reads the same to .03. Every tree, photographed or drawn, is scaled to one height (500 px) and read by one rule:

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

Mean, and the range of the seeds. **Proposed**: `apicalControl` .75 to .66, `whorlStrength` .5 to .8, `twigReachM` .62 to .42, `twigRadialScale` .87 to .6.

| Age | | Sky | Hidden | Width | Height m | Shoots | Full-tree triangles |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 12 | photographs | .31 | .92-1.00 | .55-.88 | | | |
| | shipped | .34 (.30-.39) | .75 (.63-.87) | .58 (.46-.76) | 4.3 | 2,404 | 5.7 M |
| | proposed | .25 (.21-.29) | .73 (.65-.89) | .61 (.53-.69) | 3.5 | 4,072 | 6.6 M |
| 30 | photographs | .12-.18 | .57-.99 | .57-.85 | | | |
| | shipped | .29 (.24-.36) | .64 (.43-.86) | .58 (.47-.74) | 13.9 | 30,464 | 71.5 M |
| | proposed | .21 (.19-.22) | .80 (.73-.87) | .66 (.58-.76) | 9.6 | 44,575 | 71.6 M |
| 60 | photographs | .09-.24 | .49-.93 | .55-.74 | | | |
| | shipped | .24 (.20-.30) | .67 (.58-.77) | .35 (.26-.48) | 30.4 | 139,428 | 326.8 M |
| | proposed | .18 (.16-.20) | .76 (.66-.85) | .57 (.35-.93) | 19.8 | 185,811 | 298.3 M |

The triangles are the finest tree's. The steps, memory and build time are not measured yet (R5).

**The proposed tree is shorter**: 31 % at 30 years, 35 % at 60. The shipped 30 m at 60 years lies above the 23 m in 50 years published for good ground; about 20 m lies inside it. Part of the gain in fullness is this smaller tree.

## The causes

**1. Leaf the tree grew is never drawn.** The grower gives a 30-year spruce 250 to 290 m² of leaf and shades the crown with all of it. The packer then seats that leaf as needle shoots 16 cm long, and a shoot goes only where a twig is long enough (`allocate_conifer_spans`). What finds no twig is dropped and nothing says so. Seeds 1, 2, 5 and 9, on `885b5089d`:

| Leaf not drawn | 12 y | 30 y | 60 y |
| --- | --- | --- | --- |
| shipped | 0 to 12 % | 11 to 39 % | 0 to 14 % |
| `twigReachM` .45 with stronger side growth | 0 | 0 to 1 % | 0 |

`twigReachM` sets the shoot's length: .62 draws 16 cm, .45 draws 12 cm, and the leaf fits. It moves no height.

**2. Side limbs are held back too hard.** `apicalControl` .75 keeps limbs short against the leader. At 60 years the tree is a column .35 as wide as tall; the photographs are .55 to .74.

**3. Limbs are gathered too loosely in whorls** (`whorlStrength`), and **twigs near the trunk are kept too short** (`twigRadialScale`): sky between the tiers, and the trunk in view.

Needle years, shade death, crown clearing and droop are not the cause. More side shoots a year (`branchReadiness`) fills the crown but costs a fifth of the height, and is not needed.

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
| **proposed** | .26/.76/.59 | .21/.82/.68 | .19/.79/.64 | 19.8 m |
| proposed, `twigForkProb` 1, `budStockPerM` 120 | .24/.78/.59 | .20/.88/.68 | .18/.81/.64 | 19.8 m |
| that, with `apicalControl` .69 | .25/.75/.56 | .20/.90/.63 | .19/.82/.50 | 22.0 m |

The third and fourth draw about a fifth more shoots at 30 years than the proposed tree.

## Pictures

Every tree at one height: photograph, then shipped and proposed for seeds 1 and 5.

![12 years](side-12.jpg)
![30 years](side-30.jpg)
![60 years](side-60.jpg)

## What the proposal does not reach

- **The foot at 12 years.** The photographed young trees are clothed to the ground; ours show the lowest tenth or more of a stout trunk, and hide .73 of it where the photographs hide .92 and more. No row tried moves it, `crownClearStrength` at 0 included. The cause is not found.
- **30 years stays a little open**: .21 against .12 to .18.
- **Width at 60 years spreads too far**: the seeds run .35 to .93, the photographs .55 to .74.
- Bare inner limbs still show beside the trunk. A limb thicker than 3.6 cm in radius bears no side shoots (`twigs.rs`, `r_frac`).

## Another conifer

The Scots pine drops leaf by the same rule and more of it: 66 to 73 % at 12 years, 65 to 68 % at 30, 52 to 64 % at 60 (four seeds, `885b5089d`). Reported, not changed.
