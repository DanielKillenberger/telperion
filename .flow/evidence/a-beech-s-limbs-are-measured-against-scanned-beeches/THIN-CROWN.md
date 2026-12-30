# Why our beech's crown is thin

30 Dec 2026. A throwaway build ([thin-crown-trial.diff](thin-crown-trial.diff)), no product code, no row moved. It asks what the leaf area is, where it sits, and what holds it back.

**The crown has leaf enough. It has too few side shoots to put it on, and those it makes are too long.** The new forest beech at 100 years carries twice a real one's leaf, spread over five times the ground. Neither light, nor a shaded leaf's upkeep, nor the life or number of short shoots is the brake. The law is `lateral_burst` in `grow/trait_curves.rs`: how many side shoots a yearly shoot bears (`branchReadiness`) and how long they are against their parent. With four times the side shoots, each half as long, leaf over ground goes from 2.1 to 6.0, and leaf in a cubic metre of crown from .22 to .82. Real forest beeches have 4.2 to 5.6 and .76 to 1.05.

**It is a proof of the cause, not a beech.** That trial tree is a dense cone, 26 m tall for 33. A real beech has a dense roof and a bare inside.

## 1. Leaf over ground

Leaf area over the ground inside the crown's outline. Middle of six seeds.

| | Leaf, m² | Ground, m² | Leaf over ground | Leaf in a m³ of crown |
|---|---|---|---|---|
| **Real, forest, 120 years**, three felled trees (a) | 241, 237, 93 | 43, 52, 22 | **5.6, 4.5, 4.2** | 1.05, .76 for two |
| **Real stands** (b), (c) | | | **7.4** (5.6 to 9.5), old stands; 6.4 at 31 to 38 years | |
| Shipped, forest, 40 | 238 | 68 | 3.4 | .83 |
| Shipped, forest, 100 | 241 | 113 | 2.0 | .52 |
| New, forest, 40 | 114 | 53 | 2.2 | .47 |
| New, forest, 100 | 495 | 243 | **2.1** | **.22** |
| Shipped, alone, 40 | 418 | 100 | 4.7 | .86 |
| Shipped, alone, 100 | 469 | 141 | 3.5 | .68 |
| New, alone, 40 | 612 | 122 | 4.9 | .71 |
| New, alone, 100 | 2734 | 639 | 4.2 | .30 |

No measured leaf area of a beech that always stood alone was found. The lone rows have nothing to be held against.

In the real trees the topmost metre is the densest, up to 2.4 m² in a m³ (a). Our new tree's top three metres hold .39.

## 2. Where the leaf sits

Limbs over 2.5 m, from the trunk outwards in fifths. New rows, forest, 100 years, three seeds.

| Fifth of the limb | 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|
| Leaf on a metre of wood, m² | .59 | .81 | .91 | 1.10 | 1.24 |
| Wood that bears leaf | .90 | .93 | .93 | .99 | 1.00 |
| Wood too thick to bear | .04 | 0 | 0 | 0 | 0 |
| Wood where a leaf would not pay | .06 | .06 | .07 | .01 | 0 |
| Room, would pay, yet bare | 0 | 0 | 0 | 0 | 0 |

- **The inner shoots are not dead and not bare. They were never made.** Nine tenths of the inner wood bears leaf, but there is little wood: one stem of leaf, no side branches. That is why it reads as tufts.
- At 40 years with the shipped rows some of it is death by shade: over a third of the innermost fifth.
- All wood has its room for leaf 84 to 94 % full. More leaf needs more shoots.
- **The edge of our crown is the empty part.** Leaf over ground falls from 9.4 beside the trunk to .3 at the edge. One study infers 17.6 at the centre and 4.0 at the edge for beech, from water held in the crown (d).
- Real beeches are not full inside either: they are rings around "a leafless central space" under a "more or less dense cupola or roof", and leaf clouds fill 10 and 18 % of two crowns (a). So the aim is a closed roof, not leaf everywhere.
- The scans are leafless, so they cannot show where leaf sits.

## 3. What limits it: each thing changed alone

New rows, forest, 100 years, three seeds. Real: 4.2 to 5.6 and .76 to 1.05.

| Changed | Leaf, m² | Leaf over ground | In a m³ |
|---|---|---|---|
| Nothing | 457 | 2.0 | .21 |
| **Light passed on:** leaf stops .30 of it, not .52 | 1355 | 3.1 | .25 |
| **Shaded leaf's upkeep:** leaves breathe nothing | 630 | 2.3 | .21 |
| Shade leaves lighter, as measured | 410 | 1.8 | .19 |
| **Life of a short shoot:** every one renewed | 425 | 2.2 | .24 |
| No limb ever shed | 457 | 1.2 | .16 |
| **Buds that open:** every one that has room and pays | 456 | 2.1 | .21 |
| Room for twice the short shoots a metre | 488 | 2.4 | .29 |
| **Leaf size:** twice the leaf a short shoot | 488 | 2.4 | .31 |
| Leaf earns half as much again | 1945 | 3.0 | .20 |
| Twice the leaf for the same sapwood | 735 | 2.4 | .22 |
| **Side shoots:** four times as many | 746 | 4.5 | .60 |
| Side shoots half as long | 291 | 2.3 | .25 |
| **Both** | 321 | **5.8** | **.82** |

- **More carbon makes a larger crown, not a denser one.** Every change that earns more leaves the density where it was.
- Letting more light through helps most of the five suspects, but .52 is right: .51 is measured in beech stands (e).
- Six seeds with both: leaf 312 m² (264 to 326), ground 51 (40 to 59), 6.0 (5.5 to 6.6), .82 (.68 to .90), top three metres 1.2. Height 26 m (24 to 27), trunk 47 cm.
- It holds at 40 years: 1.7 becomes 5.5 (three seeds). The tree falls from 16 to 13 m.
- The wood's height is not the cause: with the wood half as tall as the tree, 2.6 and .25.

**Why the law does this.** A yearly shoot bears `branchReadiness` × (its length ÷ the longest possible shoot) × vigour side shoots. With the new rows that is at most 1.5 on a full 80 cm shoot, and .08 on one of 4 cm, the usual length at 100 years. So a crown is a few long lines. The new rows made it worse: they took `branchReadiness` from 4.45 to 1.5, because that kept the height.

**Rows alone get part of the way.** Three seeds, `branchReadiness` 6 for 1.5:

| With it | Height, m | Leaf over ground | In a m³ | Top three metres |
|---|---|---|---|---|
| nothing else | 22.6 | 4.5 | .59 | .55 |
| `paStepBranch` .6 for .28 | 34.9 | 3.9 | .38 | .42 |
| `apicalControl` .4 for .05 | 26.8 | 4.6 | .55 | .96 |
| `apicalControl` .8 | 28.8 | 4.2 | .57 | 1.12 |

What no row says directly is how long a side shoot is against its parent: half, a constant (`lat_flush_ratio`), then age.

## Is it one cause for all species?

**Not in the light, and not in upkeep.** In side shoots, the same lever moves every species tried. Own shipped rows and surroundings, 40 years, three seeds. Leaf over ground, then leaf in a m³:

| | As it is | Leaf breathes nothing | Leaf stops .6 of the light | Side shoots × 4 | × 4, half as long |
|---|---|---|---|---|---|
| Norway spruce | 9.2 / .95 | 11.6 / 1.04 | 16.4 / 1.32 | 10.6 / 1.54 | 14.9 / 1.91 |
| Scots pine | 3.7 / .98 | 4.9 / 1.09 | 6.0 / 1.30 | 5.5 / 1.81 | 8.0 / 3.04 |
| Silver birch | 3.2 / .58 | 4.1 / .64 | 5.4 / .80 | 3.9 / .85 | 8.0 / 1.39 |
| Oregon white oak | 3.7 / .95 | 3.7 / .89 | 4.2 / .99 | 5.1 / 1.38 | 6.8 / 1.48 |
| Ordinary tree | 3.7 / .90 | 3.9 / .85 | 4.7 / 1.02 | 4.9 / 1.54 | 6.8 / 1.81 |
| Japanese maple | 3.6 / 1.24 | not run | not run | 6.3 / 2.57 | 8.2 / 3.09 |

Each of them pays with height, a fifth to a third for four times the side shoots alone. **Our spruce is not short of leaf:** 9.2 over ground. If it looks open at 40 years, the cause is where the leaf sits or how it is drawn, not how much there is. Whether the others need more was not checked against measured trees.

## What I propose, for the host to decide

1. **Rows first:** climb the forest beech again with `branchReadiness` near 6 and `apicalControl` .4 to .8, and hold leaf over ground (4.2 to 5.6), density (.76 to 1.05) and the dense top as targets beside height and first limb. No climb so far had leaf density in its score, so each one was free to thin the crown.
2. **Only if that falls short, one row:** a side shoot's length against its parent, now the constant half. It is a cause, not a shape: how strongly a shoot holds back its side buds. At .5 nothing changes.
3. **The roof is a second question.** The trial is a cone. A closed roof needs the top to stop leading at some height, and limbs to reach the light there.

## Sources

- (a) Fleck, S. (2002), [thesis, Bayreuth](https://epub.uni-bayreuth.de/id/eprint/264/1/FleckDiss.pdf). Read. Beeches Bu38, Gr12, Bu45. The quoted words are from it.
- (b) Leuschner and others (2006), [Plant Ecology](https://link.springer.com/article/10.1007/s11258-006-9127-2), 23 mature stands. Only a search extract; the paper would not open.
- (c) Hesse, 31 to 38 years: taken from [CARBON.md](CARBON.md), where its source is.
- (d) Frischbier and others (2019), [Geosciences 9, 393](https://www.mdpi.com/2076-3263/9/9/393). The edge figure may be up to 7.8.
- (e) Hagemeier and Leuschner (2019), [Forests 10, 925](https://www.mdpi.com/1999-4907/10/10/925).

## Weak points

- Three felled trees from one region carry the density target. All stood in a forest; none was 40 or alone.
- Three seeds in sections 2, 3 and the species table; six in section 1 and for the winning trial. Single trees spread by up to half.
- The outline is a convex hull. It flatters no one, but for a crown with a few long limbs it counts much empty ground.
- "Four times" and "half" are round numbers that happened to fit. They were not searched.
- "Half as long" was put on side shoots at birth and on every later year of a side axis. A row would have to say which.
- No side shoots were counted on real beeches here, so the number is inferred from the leaf's density. A count on a real yearly shoot was looked for; both papers refused to be read.
- In "shade leaves lighter" the cost of building a leaf stayed the same.
- With four times the side shoots, the lone beech on the shipped rows stops growing early (6 m). The new rows do not.
- Nothing was judged in the drawn tree, only from the leaf's own places. The card was not used.

Scripts: [thin_kit.py](thin_kit.py), [thin_area.py](thin_area.py) (1), [thin_limb.py](thin_limb.py) (2), [thin_alone.py](thin_alone.py) and [thin_side.py](thin_side.py) (3), [thin_page.py](thin_page.py) (six seeds, pictures).
