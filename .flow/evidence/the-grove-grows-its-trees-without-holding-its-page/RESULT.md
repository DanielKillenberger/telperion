# Result: the Grove grows its trees without holding its page

Measured 27 Dec 2026 on the live page: headless Chromium, 1280 × 720, fresh profile, empty driver cache, RTX 3080. "Master" is `087aa58b9`.

## Time and the page's own thread

Four visits each by turns, load 3 to 17.

| | Master | Here |
|---|---|---|
| First tree drawn | 12.7, 7.6, 7.3, 7.4 s | 7.2, 5.4, 5.6, 4.5 s |
| All eight stand | 16.4, 10.5, 9.9, 10.3 s | 7.2, 5.4, 5.6, 4.5 s |
| Longest task of the page's thread | 2,969, 1,776, 1,475, 1,766 ms | 75 ms, then none over 50 ms |

First and all are the same moment here: the trees are grown before the renderer is ready to take them.

`npm run test:first-visit` with `PAGES=grove`: green here (Grove 142 ms, Landscape 171 ms), red on master (Grove 1,696 ms over a limit of 438 ms, Landscape 169 ms).

## The picture

Canvas pixels against master, wind still, all eight trees standing. Master against itself: 0 in all three views.

| View | Differ, of 921,600 |
|---|---|
| Establishing | 0 |
| Hero Close-up | 0 |
| Hero Close-up, opened fresh | 0 |
| Wide All 8, opened fresh | 0 |
| Wide All 8, after the establishing view | 118, at most 25 of 255 |

"Opened fresh" means that the camera was in that view before the first tree stood. Master is blocked while it grows and loses a click, so a copy of it was started in the view; that is its only difference.

The 118 are twigs of the front birch. It is near in the opening view, and master keeps drawing its twigs from there when the camera leaves; without the opening view they are gone on master too. A tree sent by a worker goes back to the wood any other tree at that distance has.

Before the worker format carried the leaf's sections, the close-up differed in 30,564 pixels. The sections cost 92 to 204 bytes for each tree (oak 156, birch 140, beech 108, spruce 100).

## Trees arriving while the camera moves

The canvas was kept for each of 263 frames, from the first tree to 4.3 s later, while the camera turned and then flew forward through the trees. The first frame already shows all trees whole, with their shadows. Frames of the arrival and of three changes between a middle and a near tree were looked at side by side: no flash, no hole, no missing tree. In the others the mean brightness was read; it runs smoothly except where the camera passes through a crown.

## Larger forests

One visit, the forests chosen after the eight stood.

| Trees | All stand after | Longest task of the page's thread |
|---|---|---|
| 64 | 5.1 s | none over 50 ms |
| 256 | 17.0 s | 95 ms |

New seeds and the way back to eight work as before. 1,024 trees were not tried.

## What it changes elsewhere

The Landscape and the Studio take the same worker format, so their leaves are drawn at full sections now too. `landscape-leaves-before-after.jpg` shows a near oak of the Landscape, enlarged: the change is barely visible.

## Tests

- `a_packed_tree_is_the_picture_its_recipe_is_far_near_and_leaf_by_leaf`: a tree sent by a worker draws the pixels of the same tree grown on the page. Red with the old format, and red with the old near line.
- `every_species_leaf_arrives_whole`: every field of a leaf shape survives the way; a lost one is named.
- `a_tall_tree_past_the_near_line_is_wanted_before_closer_short_ones`.
- `apps/grove/grove-forest.test.ts`: the order of the trees, a failed tree, near detail asked once, stopping.

## The home page after the freeze fix (#422)

Asked with this task: does that fix make the home page's first tree later? No. Built sites from before (`76bb163f6`) and after (`4b8bde1b2`), four visits each by turns: before 4.4, 5.1, 4.4, 6.2 s; after 4.4, 4.5, 3.6, 4.1 s.
