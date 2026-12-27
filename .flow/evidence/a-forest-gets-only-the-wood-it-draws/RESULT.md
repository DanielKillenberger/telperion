# Result: a forest gets only the wood it draws

27 Dec 2026, on 3e67dc6bb.

**Memory of one model**, built as the forest asks (`foliage`, `steps` with `finest: 0.07`), seed 1, in Node 1 process a tree. "Page" is every array handed to the page; "wood" the wood's part of it.

| Tree | Triangles of wood | Wood, MiB | Page, MiB | Process at its peak, MB |
|---|---|---|---|---|
| Norway spruce, 30 | 1,653,506 → 95,969 | 32.7 → 1.9 | 60.9 → 30.1 | 270 → 227 |
| Oregon white oak, 30 | 460,904 → 36,594 | 8.7 → 0.7 | 21.4 → 13.4 | 144 → 131 |
| European beech, 30 | 1,729,870 → 60,596 | 33.0 → 1.2 | 91.9 → 60.2 | 330 → 297 |
| Norway spruce, 60 | not counted | 146.6 → 8.4 | 299.1 → 160.9 | 903 → 763 |

**What does not fall.** The core still builds the whole wood before it cuts it: its own memory is 121.8, 38.6, 164.5 and 550.6 MiB in these four, before and after. Once a forest is made it holds the same as before; the saving is in the outputs a page keeps until then, or for good if it does not let go of them.

**The module** is 5,275 bytes larger (1,595,983).

**Pictures.** `apps/three-forest`, birches with near trees on their own limbs and shadows, 640 × 400, headless Chromium drawing in software, one instant: once with whole wood served in place of the limbs, once as shipped. Equal to the byte from the ground (90 near meshes) and from above (48). Playwright drew them, since the comparison needs a scripted page at one exact instant; both pictures were looked at.

**In the repository.** `packages/three/forest.test.ts` compares the limbs with those the forest cuts from the whole wood, for a spruce, an oak and a cherry of 15 years with motion: the same triangles, bounds, leaves, organs and steps. A second test holds the refusal without `steps`.

**Not compared:** a forest on a hardware card, and WebGPU. The arrays the forest draws from are equal, so nothing there can differ by this change.

**Found on the way, not changed.** The bark's range crosses to the page in sixteen bits over 1,024 m (`src/browser/core.ts`, `chunks`) and starts over past that, so wood whose path is longer gets a wrong bark scale and loses limbs in a forest. That was so before; the limbs are judged by the same wrapped range, held by `limbs_are_judged_over_the_range_the_page_gets`. No shipped tree comes near it.
