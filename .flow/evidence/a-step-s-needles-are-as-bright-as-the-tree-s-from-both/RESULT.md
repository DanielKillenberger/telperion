# A step's needles are as bright as the tree's from both sides of the sun

28 Dec 2026, RTX 3080, WebGL unless said. Brightness is a share of the tree's own, in the order sun behind the camera, sun ahead, from above; a range runs over the steps, each the mean of three seeds (`light.page.mjs`). Before is master 057419081.

## The causes (R1)

Spruce of 9 and 12 years and pine of 40, each cause put right alone (`parts.page.mjs`).

- **Gloss.** A step's leaf had the stock mirror of 0.04 where the leaf's own maps give the species' reflectance.
- **Sides.** A needle is closed and never shows the paler inside. A step's strip showed it half the time.
- **Turn.** A needle is round and its normal turns from side to side. A step's strip was level, a mirror to a sun behind the eye.
- **Sun let through.** `lit` was worked out as if leaves were strewn evenly: 0.25 to 0.45 on conifers where 0.8 to 0.97 was right. Needles on one shoot stand too near to shade each other in a shadow map.
- **Margin colour**, found on the way: a leaf without a place on itself took its margin's colour almost whole, which made an oak's step 1.24 once it had its own surface.

## Brightness (R2)

| Tree, years | Before | After |
|---|---|---|
| Spruce, 9 | 1.02-1.07 / 0.84-0.85 / 0.88-0.90 | 1.02-1.07 / 1.00-1.03 / 0.94-0.96 |
| Spruce, 12 | 1.00-1.07 / 0.85-0.86 / 0.87-0.90 | 1.01-1.05 / 0.99-1.04 / 0.93-0.96 |
| Spruce, 30 | 1.01-1.15 / 0.85-0.89 / 0.87-0.92 | 1.01-1.10 / 0.96-1.02 / 0.91-0.98 |
| Spruce, 60 | 1.03-1.23 / 0.85-0.90 / 0.86-0.90 | 1.02-**1.16** / 0.92-0.99 / 0.91-0.94 |
| Pine, 40 | 0.94-1.08 / 0.85-0.92 / 0.89-0.96 | 1.01-**1.15** / 0.98-1.05 / 1.01-1.08 |
| Birch, 40 | 0.97-1.05 / 1.00-1.05 / 0.96-1.05 | 0.97-1.06 / 1.04-1.08 / 0.98-1.06 |
| Oak, 40 | 1.04-1.08 / 0.99-1.08 / 0.96-1.03 | 1.06-1.10 / 1.00-1.09 / 0.98-1.04 |
| Japanese maple, 40 | 0.95-0.99 / 0.88-0.96 / 0.91-0.93 | 0.99-1.03 / 0.94-1.03 / 0.96-0.98 |
| Cherry, 40, in flower | 0.96-1.03 / 0.94-1.02 / 0.98-**1.16** | 0.98-1.06 / 0.96-1.04 / 1.01-**1.19** |

In software, against the sun, the spruce of 9 years at 0.28 m: 0.801, 0.828 and 0.840 before, 0.968, 1.058 and 0.976 after.

What stays outside 10 %: with the sun behind, the steps of the spruce of 60 years from 3.2 m up, 1.12 to 1.16 (1.16 to 1.23 before), and the pine's of 3.2 m, 1.15 (1.08 before), a tree some 20 pixels tall. The cherry in flower from above, 1.16 to 1.19, was 1.13 to 1.16 before; its cause was not looked for, and it is not one of the criterion's trees. The conifers' cause is the law by which a leaf's own shade grows with the angle between eye and sun (`tree_within`). With the sun behind, a coarse conifer piece needs about 0.85 of its full shade where the law gives a third, and from above about half. One law of one angle cannot give both, and the forest shares it.

Broadleaves: oak and birch come out 1 to 6 points brighter against the sun, inside 10 % (host, 28 Dec 2026). The leaves of an oak's step face eye and sun 6 to 8 % more squarely than the tree's, on master too; the too dark `lit` hid it. The coarse leaf mesh is 1 to 2 % of that. Spec: `a-distant-step-s-leaves-face-as-the-tree-s-leaves-do`.

## From step to step (R3)

The largest change between neighbouring steps, in points, sun behind / ahead / above:

| Tree, years | Before | After |
|---|---|---|
| Spruce, 9 | 4.7 / 0.7 / 1.9 | 5.1 / 3.0 / 1.5 |
| Spruce, 12 | 5.5 / 1.5 / 2.4 | 2.9 / 4.7 / 3.0 |
| Spruce, 30 | 3.8 / 2.7 / 2.9 | 2.5 / 1.7 / 2.4 |
| Spruce, 60 | 6.1 / 1.8 / 2.0 | 5.7 / 2.3 / 2.6 |
| Pine, 40 | 9.4 / 2.7 / 3.0 | 9.5 / 5.7 / 3.7 |
| Birch, 40 | 5.6 / 3.4 / 4.8 | 5.2 / 4.5 / 5.2 |
| Oak, 40 | 3.2 / 9.4 / 2.9 | 2.9 / 9.3 / 3.3 |
| Japanese maple, 40 | 2.0 / 4.0 / 1.3 | 1.7 / 2.8 / 1.1 |

So the criterion is not met to the letter: the largest jump of a tree in any view is as before or smaller, but against the sun it grew on four trees, by 3.2 points at most (spruce 12) and to 5.7 (pine). Before, every step of a conifer was dark by the same 15 %, which hid how much single coarse steps differ by chance.

## What did not change, and the cost (R4)

- Positions and indices are the same, so cover, outline and triangles are. `steps/tests.rs` and `three-steps.mjs` hold them.
- Making the steps, least of four, before and after: spruce 12 259 and 372 ms, spruce 30 1,408 and 1,726, pine 40 421 and 549, birch 40 1,881 and 1,933, oak 40 464 and 526.
- `dist/three.js` 19,987 bytes before, 20,511 after. `dist/telperion.wasm` 1,971,776 bytes joined with master f462cafa2: the change adds 10.7 kB, and four sorts of the cut code through the core's `sort_by` took 33 kB off.
- Frame time: @FRAME@
- A conifer's step carries `aAlong`, 12 bytes a vertex, which it did not before.

## The bias

The count takes a shadow map's bias as 5 cm along the leaf's normal, as the harness has it. Against a map with 1 cm the steps are 5 to 15 % too bright against the sun, because the tree itself gets darker there (`parts.page.mjs`, option `bias`).

## Pictures (R5)

Before, tree and after, drawn by `stand.page.mjs`: a stand of spruces of 30 years at 25, 100, 300 and 1,000 m in all three views, and nine trees from both sides of the sun. They are with the host.
