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

Under WebGPU, after only: spruce 9 and 12 lie inside 10 %, spruce 30 but for 1.105 with the sun behind at 4.53 m, the birch inside. The pine's step of 3.20 m is 1.17 with the sun behind and 1.12 from above. The oak reads 1.102 to 1.104 with the sun behind at 2.26, 1.13 and 0.80 m. The spruce of 60 years, two trees, reads 1.10 to 1.21 with the sun behind from 2.26 m up. The Japanese maple is up to 19 % too dark against the sun, because the card cuts its leaves too small there (`a-cut-leaf-keeps-its-size-under-webgpu`).

Spruces of 25 and 40 years were read for the check's known limits, three trees each: at 25, with both renderers, every step of which there are two trees lies inside 10 % in all views, down to 0.07 m; at 40, WebGL alone, all from 3.2 m down to 0.2 m do, and the two coarsest reach 1.10, 0.91 and 0.90.

The release check reads ten trees at a sharper picture, down to 0.4 m, and one tree below (`three-steps.mjs`, 29 Dec 2026). It is kinder to the coarse steps than the three trees above, and its figures are the ones that count:

| Tree, years | Renderer | Result |
|---|---|---|
| Pine, 40 | WebGL | inside; the 3.20 m step 1.07 / 0.98 / 1.06 |
| Pine, 40 | WebGPU | the 3.20 m step 1.09 / 1.01 / 1.09; **the 0.10 m step 1.112 against the sun**, three trees 1.10 to 1.11, master 0.98 |
| Oak, 40 | WebGPU | inside its bounds |
| Spruce, 25 | both | inside; its lowered limits are gone |
| Japanese maple, 40 | WebGL | inside |
| Japanese maple, 40 | WebGPU | light inside its bounds; cover from above and outline miss theirs as on master, which misses two of light as well |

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

So the criterion is not met. With the sun behind, the largest jump shrank or stayed but for spruce 9 (4.7 to 5.1) and the pine (9.4 to 9.5). Against the sun it grew on five trees, by 3.2 points at most (spruce 12) and to 5.7 at most among the conifers (pine). From above it grew by up to 0.7 on five. The host accepted that on 28 Dec 2026, to be said plainly. Before, every step of a conifer was dark by the same 15 %, which hid how much single coarse steps differ by chance.

## What did not change, and the cost (R4)

- Positions and indices are the same, so cover, outline and triangles are. `steps/tests.rs` and `three-steps.mjs` hold them.
- Making the steps, least of four, before and after: spruce 12 259 and 372 ms, spruce 30 1,408 and 1,726, pine 40 421 and 549, birch 40 1,881 and 1,933, oak 40 464 and 526.
- `dist/three.js` 19,987 bytes before, 20,586 after. `dist/telperion.wasm` 1,971,776 bytes joined with master f462cafa2: the change adds 10.7 kB, and four sorts of the cut code through the core's `sort_by` took 33 kB off.
- Frame time grew, so the criterion is missed there; the host accepted it on 29 Dec 2026. `npm run bench:game` against master 057419081, 3,788 spruces drawn as steps alone, colour pass before and after: 0.547 and 0.662 ms from 60 m (the second had not settled), 0.825 and 0.993 from 150 m, 0.543 and 0.621 from 1,070 m. The shadow pass is the same within 0.02 ms, and so are the triangles. A step's leaf now runs through the same shader function as the near leaf; a cheaper one would be a second copy of it.
- A conifer's step carries `aAlong`, 4 bytes a vertex, which it did not before: the six models' meshes take 42.3 MB in place of 38.9.

## The bias

The count takes a shadow map's bias as 5 cm along the leaf's normal, as the harness has it. Against a map with 1 cm the steps are 5 to 15 % too bright against the sun, because the tree itself gets darker there (`parts.page.mjs`, option `bias`).

## Pictures (R5)

Before, tree and after, drawn by `stand.page.mjs`: a stand of spruces of 30 years at 25, 100, 300 and 1,000 m in all three views, and nine trees from both sides of the sun. They are with the host.
