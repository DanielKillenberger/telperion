# The Studio blends trees by the core's rule: result

Measured 26 Dec 2026 on the owner's desk (RTX 3080), base 9bc0d5f1d.

## Was the core's blend reachable from the browser?

No. `blend::centroid` takes one, two or three species, but no Wasm file exported it. It is now exported from `telperion-render.wasm`, the file the Studio loads before it shows any tree, as `blendRows`. The families cross as plain numbers, one per catalogue row, so nothing is rounded as text.

| | before | after |
|---|---|---|
| `telperion-render.wasm`, no ceiling | 4,869,376 bytes | 4,891,307 (+0.45 %) |
| the same, Brotli | 1,184,724 | 1,190,276 |
| the Studio's blend of two species, in Node, median | 0.094 ms | 0.14 to 0.15 ms |
| of three species | 0.107 ms | 0.20 to 0.30 ms |
| preparing a new pair or three, once | 0.6 to 1.0 ms | 1.1 to 2.0 ms |

The npm package's `telperion.wasm` exports nothing new.

## R1: no rule of its own

`interpolate` is deleted. Map, triangle and slider all reach `blend` in `apps/studio/tree-space.ts`, which only carries numbers to the core and back. Over all 110 ordered pairs of shipped species, the Studio's family and the one a native build of the core's `centroid` makes differ in no bit of any row.

## R2: the first step

`apps/studio/tree-space-walk.test.ts` grows every shipped species and the tree a millionth of the way to every other: 110 ends.

- **On the old rule it is red at 25 ends**: the 18 the spec names (spruce 3, pine 4, birch 4, willow 4, palm 3) and 7 more at Telperion and Laurelin.
- **On the core's rule it is green.** Birch towards oak: the old rule fell from 15.2 to 8.0 m, the core's stands at 14.9 m.

At 38 ends the core's own blend moves more than 1 % at the first step. The test holds height and leaf count each on its own: the one that moved to what was measured, rounded up, the other to 1 %.

| Species | Towards | Height | Leaf count |
|---|---|---|---|
| Norway spruce | date palm | | 5.85 times more |
| Scots pine | date palm | | 1.65 times more |
| | oak, maple, beech, cherry | 1.4 % | 1.8 to 1.9 % |
| Silver birch | date palm | | 5.7 % |
| | oak, maple, beech, cherry | 1.5 to 1.6 % | |
| Weeping willow | date palm | | 6.1 % |
| European beech | oak, maple, birch, willow, palm, cherry, Telperion | | 1.1 to 1.6 % |
| Yoshino cherry | date palm | | 2.6 % |
| | oak, maple, birch, willow, Telperion | | 1.5 to 1.6 % |
| Date palm | all ten | | 1.07 % |
| Laurelin | maple, palm, Telperion | | 1.1 to 1.2 % |

Three rows were seen to move at once there: `/element/axialSegments` rounds up by one, `/traits/form/apicalRelaxHeightM` leaves 0, and the palm's supernatural switch comes on. Which row causes which end was not separated. The core's rule was out of bounds here, so these stay.

## R3: own dot and links

- A species on its own dot is itself, every value to the last bit (`tree-space.test.ts`: either end of all ordered pairs, and every corner of three). Written out as text, Telperion and Laurelin reached as the second species list some fields in another order; no value differs.
- A link to a saved tree carries the tree's own parameters and passes no blend: it opens the same tree.
- **A `/blend` link carries species and weights, no tree.** It still opens, at the same species and weights, but the tree in between now follows the core's rule. Of 165 points (a quarter, half and three quarters of the 55 pairs) 152 differ in at least one row. Old and new height:

| Link | before | after |
|---|---|---|
| oak and spruce, half (the tab's first blend) | 8.5 m | 11.9 m |
| birch and oak, half | 7.8 m | 10.5 m |
| beech and oak, half | 8.9 m | 8.9 m |
| oak, spruce and birch, a third each | 8.0 m | 12.6 m |

## R4: dragging

150 steps at one a frame, 1280×900, headless Chromium on the card; old and new rule in turn in one browser. Each round inside `telperion-heavy quiet`; three control rounds whose quiet did not hold are left out. Step: from the input event until the page is free again. Medians over the rounds, range in brackets.

| Drag | | before | after |
|---|---|---|---|
| Slider, birch to oak, 10 rounds | step, median | 9.9 ms (9.5–10.5) | 10.1 ms (9.6–10.5) |
| | step, 95th of 100 | 14.3 (11.8–28.6) | 28.6 (12.3–31.2) |
| | longest step | 45 (37–58) | 35 (33–40) |
| | steps over 20 ms, of 1,500 | 66 | 83 |
| | frames over 33.4 ms, of 1,490 | 15 | 16 |
| Map, 4 rounds | step, median | 7.8–8.4 | 7.8–8.3 |
| | step, 95th of 100 | 27.5–30.8 | 28.6–30.2 |
| | frames over 33.4 ms, of 596 | 64 | 65 |
| Control: slider, birch to spruce | step, median | 9.3–9.7 (4 rounds) | 9.4–10.0 (6 rounds) |
| | step, 95th of 100 | 11.2–12.7 | 11.4–12.9 |

The frame's median is 16.7 ms everywhere. The slider's 95th step doubles from birch to oak, and the call is not the cause: between birch and spruce, where both rules make nearly the same tree, it stays. The slow steps are few and spaced like finished trees arriving; from birch to oak about eight arrive during a drag instead of six or seven, each costing less at its worst, which carries the 95th step over the line. That reading is inferred from the control, not traced.

## R5: walked live

Birch to oak and birch to spruce at 1280×900 and 390×844: itself, the slider's first step (0.1 %), a quarter, half. Old rule above, new below; no page error. Before, the birch is a small oak from the first step; after, it stands and changes by degree. Birch to spruce looks the same in both rows.

- [Birch to oak, desktop](walk-birch-desktop-oregon-white-oak.jpg), [phone](walk-birch-phone-oregon-white-oak.jpg)
- [Birch to spruce, desktop](walk-birch-desktop-norway-spruce.jpg), [phone](walk-birch-phone-norway-spruce.jpg)

MergeFoundry's browser has no WebGPU adapter, so headless Playwright walked it.

Walked again on b8454e14b, after the first review, both ways at both sizes: at the first step the birch stands (203,905 leaves become 204,110 towards oak and 205,520 towards spruce), no page error. A `/blend` link opened cold shows no other tree before its own. `/blend?w=1e308,1e308` opens at half and half instead of taking the page down; that one was checked in MergeFoundry's browser, which draws no tree.
