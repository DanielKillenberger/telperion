# A tree opens in the browser as fast as it did in 0.5.0: results

Measured 24 Dec 2026 on the MacBook (M3 Max, Chrome for Testing, headless) with `scripts/open-times.mjs`, all sites taken in turns, load 1.9 to 5.2 beside each row. The spec's times are the desktop's, below. "0.5.0" for the cherry and the Scots pine is #227, the commit that first shipped them.

## Times on the desktop (R3)

Measured by the host on 24 Dec 2026 on master at 714a195aa, in seconds, medians of five, over the same four trees.

| | 0.5.0 | master before | now |
|---|---|---|---|
| Fresh page, all four | 1.3 to 1.7 | 3.4 to 4.6 | 1.3 to 1.4 |
| Switch, all four | | | 0.3 to 1.05 |
| First visit to the spruce | | 27.7 | 4.2 |
| Spruce, switch | 0.61 | | **1.05, over** |
| Cherry, fresh page | 1.19 (#227) | | **1.39, over** |

The spruce's fresh page is inside its 1.6 s. Two rests against 0.5.0 stay, and the host closed the spec with them named: the switch to the spruce is over its 0.7 s, and the cherry's fresh page is 17 % slower where 15 % was allowed. The causes are the ones below the next table.

## Times on the MacBook, ms until settled, medians of five

| Tree | 0.5.0 | plus 15 % | master | now |
|---|---|---|---|---|
| Norway spruce, fresh page | 436 | 501 | 1891 | **928, over** |
| Norway spruce, switch | 458 | 527 | 1259 | **696, over** |
| Oregon white oak, fresh page | 300 | 345 | 782 | 335 |
| Oregon white oak, switch | 364 | 419 | 443 | 176 |
| Yoshino cherry, fresh page | 289 | 332 | 1291 | **433, over** |
| Yoshino cherry, switch | 351 | 404 | 822 | 299 |
| Scots pine, fresh page | 785 | 903 | 1571 | 865 |
| Scots pine, switch | 767 | 882 | 1120 | 677 |

Three are over the relation to 0.5.0. None is reached without fewer leaves or flowers, which the spec rules out:

- **Spruce.** 0.5.0 drew 44,769 leaves at this age and master draws 71,369 (#299). Growth takes 430 ms on a switch and about 525 on a fresh page, where the browser is still compiling the module; it was 154 and 178. The profile is flat: yearly mechanics, light, twigs, bark surface and leaves, none above a fifth. Then 50 to 70 ms to hand the tree over and 200 to 260 ms of graphics work for the first frame, half of it the soft shadow on the leaves.
- **Cherry, fresh page.** Its forked flower stalks came after #227. Growing takes 250 ms against 57, handing over 22, the first frame about 100.

## What changed the times

- Growth starts at once instead of when the renderer is there: 64 ms after the page's start instead of about 540. The claim that growth waited for the compile was right.
- A program is compiled when a tree or view first needs it: 39 to 41 before the first picture instead of 77 to 88.
- The flowers' settling skips pairs that did not move, and the fillets' search takes fewer steps: spruce growth on a switch 460 to 430 ms, cherry 321 to 189.
- The detail steps' width search tries half as often and ends in the same cell. The steps are the same to the byte. Native, median of five: cedar of Lebanon 395 to 256 ms, western red cedar 133 to 80, krummholz pine 152 to 123, Scots pine 20 to 11, spruce 10 to 7.

## Programs (R2): 47 to 77

Counted by label for the Norway spruce; the sum is exact.

| Merge | Programs | Needed by |
|---|---|---|
| #233 | +3: bake in five steps (`bake`, `bake_height`, `bake_curvature`, `bake_surface`, `bake_mip`) where it was two | every tree's bark |
| #234 | +15: `ssao depth`, `trace`, `blur h`, `blur v`; `sky light` twice; `hdr glow extract`, `hdr composite`; `scene depth` | every lit view |
| | `scene clay`, `wood clay`, `wood clay depth`, `foliage clay`, `foliage clay depth`, `foliage clay surface` | Clay only |
| #262 | +11: a second curve set (`measure`, `choose`, `count`, `rings`, `emit`, `draws`, three `scan`, two `coarse`) for bark with sites | trees with branch scars or burls |
| #268 | +8: two more wood sets (`wood`, `wood depth` and their fades), with burls and smooth with burls | trees with burls |
| #285 | +1: `wind grid` | wind above zero |
| #286 | +2: `hdr glow down`, `hdr glow up` | every lit view |
| #306 | +1: `scene depth only` | the forest |
| later | -11: the organ's leaf programs and its selection only for a tree with flowers or fruit; the cherry gets them back and compiles 88 | flowers and fruit |

Now each is compiled when it is needed. A test counts them over the twelve presets, four views, calm and windy: a frame makes what it needs and nothing else.

## Empty driver cache (R4)

First picture, ms, Metal's cache emptied before each load, two loads each: spruce 3310 and 3323 (master 18,018 and 18,734; 0.5.0 4456 and 4648), cherry 3356 and 3417 (master 20,260 and 20,434; #227 4868 and 4693). Screenshots during the compile show nothing broken and the note "Preparing the picture…", where master claimed a count of leaves over an empty scene.

Growing in waits for each step's picture, so no year or uncut tree passes unseen while a program compiles. A grow-in of 120 steps takes 12.0 to 12.3 s for the cherry and 12.0 for the spruce; master took 19.4 and 12.4, and without the wait it was 11.4.

## The landscape test (R5)

Growth p95 on this Mac, two runs each: #227 50 to 83 ms, before #299 100, before #340 150, master 133 to 217. The page's own thread is idle; the graphics card is the limit, and one program costs it: the forest's leaves, 99 of the vegetation pass's 103 ms.

| Vegetation pass, Creekside | ms |
|---|---|
| before #299 | 39 |
| #299 | 54 |
| #307 | 30 |
| #308 | 92 to 97 |
| before #340 | 99 to 110 |
| master | 94 to 107 |
| now | 27 to 34 |

#340 did not cause it. #299 added 15 ms, and #308 (each blade with its own turn, shape and colour) tripled it. The forest laid depth first for wood and ground but not for leaves, so every hidden leaf was shaded in full. Leaves now lay their depth first, with the same outline, as in the Studio. Growth p95 is 83 ms in both runs, a whole frame at Creekside 70 to 90 ms instead of 220 to 230. The test still fails its 55 ms limit on this Mac, as it did for #227. It had no graphics adapter on a Mac at all; that is fixed.

`landscape.jpg`: Creekside, before above, after below. Four views differ from themselves on a second load as much as from the change (mean 0.18 to 1.05 of 255 against 0.21 to 1.22).

## Stills (R6)

`stills.jpg`: spruce, oak, cherry, Scots pine; far, middle, near; master left, now right of each pair. Mean difference 0.01 to 0.10 of 255 for spruce, oak and pine. Cherry 0.23 to 0.37, with 0.3 to 0.7 % of the pixels past 16: its flowers settle in slightly other places. Looked at, not told apart.

## Twelve trees in turn (R7)

In the session's browser, one page: cedar of Lebanon, cherry, coconut palm, Scots pine, krummholz pine, white oak, gorse, sugar maple, spruce, western red cedar, birch, flowering dogwood, and the cedar again. No lost device, no error. Then Leaf, Bare, Whole and Two Trees in the same page. The gift page draws, and still says so when its device is taken away.

## The earlier measurements (R1)

From the desktop's RTX 3080 while it was busy (load 8 to 60), Norway spruce, last of three loads, ms. `p` is the place in the list of merges since 0.5.0.

| Build | Programs | Fresh page | Switch | Leaves |
|---|---|---|---|---|
| p9 (#228) | 50 | 5522 | 614 | 64,641 |
| p13 (#238) | 55 | 1942 | 679 | 42,874 |
| p29 | 55 | 2550 | 770 | 35,698 |
| p52 | 74 | 3456 | 866 | 35,698 |
| p65 | 76 | 6202 | 861 | 38,249 |
| p72 (#299) | 76 | 7182 | 1317 | 71,373 |
| p78 | 77 | 4392 | 1260 | 71,373 |

Run it: `node scripts/open-times.mjs --trees norway-spruce --cases open,switch name=dist-site`.

## Suites on this Mac

Core and render: 1,482 of 1,499 pass; the 17 that fail also fail on master here (this card's rounding and its timer). Node: 843 of 845, the same two as on master. `test:render`: every preset, the ages and the views pass, then it stops at its 16.7 ms orbit limit with the oak at 27 ms, a limit set for the desktop's card.
