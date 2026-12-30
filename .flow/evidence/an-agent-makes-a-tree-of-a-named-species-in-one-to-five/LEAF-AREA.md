# Why the scale-leaved conifers stay open at 40 years

30 Dec 2026. Measured on a throwaway copy of master 9e63944f1; no row and no engine code changed. Four hand fits (those in side-buds.jpg) and the shipped Norway spruce, each a lone tree of 40 years, means of seeds 1 to 3. The older starts' limbs were measured afterwards and have their own section.

## Answer

Two causes, one on top of the other.

1. **All of them, whatever their limbs: leaf is counted at about three times what it covers.** The grower counts one side of every scale. Scales overlap and wrap the twig, so a scale shoot covers 0.34 to 0.36 of its counted leaf; a spruce shoot covers 0.69. The light law shades by the count, so it believes the crown is full and stops it there. It is none of the four causes asked about.
2. **The hand fits of hinoki, sugi and cedar also stand on poor limbs.** Their limb angles were set close up on young trees. The same foliage on the older starts' limb and form rows gives taller, much fuller trees at the same 40 years.

## Leaf per square metre of ground under the crown

"Covers" is the count times the share a shoot's broad face covers (measured on seed 1's shoot).

| | leaf counted, m² | counted per m² | covers per m² | published for the species, per m² |
|---|---|---|---|---|
| Norway spruce | 500 | 6.9 | 4.8 | 6.6 (Denmark), 8.5 to 14 (Switzerland) |
| hinoki | 354 | 6.8 | 2.5 | 5.5 |
| sugi | 212 | 5.5 | 1.9 | 4.7 to 8.6 |
| giant sequoia | 530 | 6.3 | 2.2 | up to about 7.0 dense, 2 to 3 sparse, at 22 years |
| western red cedar | 263 | 8.6 | 3.1 | none found |

Spruce, hinoki and sugi: Tadaki, FFPRI Bulletin 184, table 1, whole leaf surface halved here. Giant sequoia: O'Hara and York 2014, abstract. These are stands; ours are lone trees. Single trees (BAAD): spruce of 30 to 50 years 15.4 all-sided, about 7.7 halved (Burger 1953, 73 trees); western red cedar of 20 to 60 years 0.55 kg of leaf per m² (Brown 1978, 9 trees), which at hinoki's 4.8 m² per kg would be about 2.6. So for the cedar this shows no shortage.

## What limits it: one row moved at a time

Counted leaf per m² of ground, and counted leaf of the tree in m².

| | as is | half the shade per leaf | twice the leaf per shoot | half again more limb buds | leaf lives 1.5 times as long | no limb shed for debt |
|---|---|---|---|---|---|---|
| spruce | 6.9 / 500 | 13.4 / 1350 | 7.6 / 449 | 7.2 / 465 | 7.4 / 567 | 7.4 / 516 |
| hinoki | 6.8 / 354 | 12.0 / 875 | 8.0 / 319 | 7.6 / 299 | 7.2 / 368 | 7.3 / 340 |
| sugi | 5.5 / 212 | 9.8 / 618 | 5.9 / 178 | 6.1 / 187 | 5.8 / 226 | 6.1 / 201 |
| sequoia | 6.3 / 530 | 11.4 / 1280 | 7.4 / 477 | 7.0 / 479 | 6.7 / 579 | 6.6 / 524 |
| red cedar | 8.6 / 263 | 16.5 / 777 | 7.9 / 65 | 8.8 / 189 | 9.5 / 293 | 9.6 / 238 |

- **Number of limbs:** no. Hinoki 168 and sequoia 159 against the spruce's 149. Sugi has 114, the cedar 83, with 200 m of branch against 891. Releasing half again more limb buds left every tree with less leaf.
- **Shoots per limb:** no. 82 to 90 percent of the room for shoots is used; the spruce uses 87.
- **Shed too early:** no. Without debt shedding the leaf per ground rises by 5 to 11 percent and the tree's leaf falls.
- **Leaf per shoot:** not its amount. Doubled, the tree grows fewer branches and ends with less leaf.
- **Shade per counted leaf:** yes. Halved, every tree carries 2.4 to 3 times the leaf.

## The same foliage on the older starts' limbs

At 40 years, means of 3 seeds; the mixes chosen below. Sky is from seed 1.

| | height, m | branch, m | leaf counted per m² | covers per m² | hand fit covers | sky inside the outline | with half the shade |
|---|---|---|---|---|---|---|---|
| hinoki, mix C | 14.2 | 1240 | 12.0 | 4.3 | 2.5 | 0.49 | not run (mix A: 0.54 to 0.41) |
| western red cedar, mix A | 17.6 | 890 | 9.7 | 3.5 | 3.1 | 0.55 | 0.43 |
| sugi, mix C | 16.2 | 1030 | 10.4 | 3.5 | 1.9 | 0.53 | not run (mix A: 0.54 to 0.45) |
| giant sequoia, mix A | 12.2 | 1110 | 6.7 | 2.3 | 2.2 | 0.45 | 0.31 |
| Norway spruce | 16.5 | 891 | 6.9 | 4.8 | | 0.30 | not run |

With good limbs hinoki and sugi are nearer their published values, about three quarters of the lowest one, and still let far more sky through than the spruce. Half the shade closes about half of that gap, for the sequoia nearly all of it.

**What the sky figure misses.** It is taken inside the outline of the foliage, so a wide gap between two shelves does not count. The hand-fitted cedar scored 0.51 and looks far worse than mix A at 0.55. Judge shelves by the pictures.

**Taken back.** I first gave the cedar's short branches (200 m) as its likely main cause. That was the hand fit. With the older limbs it has as much branch as the spruce, and inside its outline it is as open as before.

Pictures at http://omarchy.tailab4e9b.ts.net:8460/leaf-area/ : `a.jpg`, `b.jpg` (hand fits, as is and with half the shade); `hinoki.jpg`, `cedar.jpg`, `sugi.jpg`, `sequoia.jpg` (mixes A, B, C and the hand fit F, all at 40 years).

## The repair I would propose (not built)

Count a shoot's leaf, for light and for carbon, at what it covers, measured from the shoot's own geometry. No new row and no conifer branch. Lowering `extinctionK` in the conifers' presets would hide the same error in a cited row.

Tried in the simplest form, by lowering leaf per shoot to the covered share: covered leaf per m² becomes hinoki 5.4, sugi 4.6, sequoia 4.7, red cedar 7.8, spruce 6.6. The first three, still on the hand fits' limbs, then sit at or near their published values. The cedar would sit far above the one figure we have.

## Not known

- The face is the broad side. Averaged over all directions a shoot covers less: 0.20 hinoki and cedar, 0.26 sugi, 0.28 sequoia, 0.50 spruce. Which of the two the light law should use is a design choice; the gap to the spruce is there either way.
- Photosynthesis per counted leaf would have to change with it, and the simple form does not separate the two.
- Every tree would change. The covered share of broadleaves was not measured.
- Cost: with half the shade the trees carry 2.4 to 3 times the shoots (hinoki 123,000 to 309,000 on seed 1), so drawing cost rises.
- The hand fits are also short: 8 to 12 m at 40 years (spruce 16.5 m).
