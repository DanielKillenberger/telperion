# Distant crowns keep their cover

Measured 24 Dec 2026 on an RTX 3080, against master at `bdf004276`.

## Cover of a whole crown

How much sky the crown hides, against the same crown drawn from its full leaves at the same size. The tree stands 320, 160 or 80 px tall.

| Tree | 320 px before | 320 px now | 160 px before | 160 px now | 80 px before | 80 px now |
|---|--:|--:|--:|--:|--:|--:|
| Oregon white oak | −15 % | −2.0 % | −22 % | −1.6 % | −17 % | −6.3 % |
| Ordinary | −5 % | +0.1 % | −2 % | +1.1 % | +16 % | +3.7 % |
| European beech | −10 % | −0.5 % | −9 % | −1.6 % | −3 % | −4.9 % |
| Norway spruce | +11 % | −2.3 % | +22 % | −6.5 % | +45 % | −10.2 % |

One of the twelve misses the aim of 10 %: the spruce at 80 px, by 0.2.

## What was wrong

- **The size of the kept leaves.** A thinned crown drew its leaves larger by one exponent for all trees. Leaves that lie over one another hide less than their area, and how much less depends on how crowded the crown is. The core now counts that with the leaves, in 0.05 ms for the shipped oak, and waits for no card.
- **The simpler shapes of a leaf.** Their corners lay on the outline, so each lost area: a coarse oval is smaller than the oval. Their rows are now widened until they hide what the full leaf hides. Every shipped leaf and level reads 0.98 to 1.02 (`a_leaf_hides_as_much_sky_at_every_level`, limits 0.95 and 1.05).
- **The far edge of a cut leaf.** The far mask was a guess, 1.3 times the blurred outline. The coarse steps of the leaf's map now hold the share of the mesh the leaf covers, so the far view needs no factor (`a_far_leaf_covers_as_much_of_its_mesh_as_a_near_one`).
- **Every cut leaf missed the same spot.** Alpha to coverage opens the same quarter of a pixel for each of them, so leaves over one another never filled it. Each leaf now starts from a sample of its own.

- **One sample a pixel.** The water's mirror, and a device without multisampling, drew a far cut leaf whole or not at all. Each leaf now has its own threshold there: a 30-year oak at 160 px covers 0.0854 of the frame with one sample and 0.0840 with four.

The Studio's shadows, the forest and its shadows, and a share of the leaves asked for through the Unreal library all follow the one rule of size.

## The tests that failed on this card

- `thinning` and `prefix_lod` now measure cover directly. Every limit is as it was. Both pass.
- With the crowding of a crown left out, they fail for Ordinary (+22 %) and the oak (+35 %).

## What else changed

- Leaves are placed by their finest shape, so none moves when a simpler shape does.
- A widened shape is drawn from the distance it was cut for. Counting how far its corners moved as a new error made the nearest oak and birch keep one more shape ready, and cost up to 9.8 % of a close view's frame time.
- A leaf's levels are part of its bounds. They grew a little for five presets, and the output pins were renewed for that and for the wider rows.

## The landscape page

`npm run test:landscape`, 256 trees, master `8e3f7ce22` and this branch `48bd1a103` in turns, twice each, in one hold of the card. MergeFoundry's own browser has no graphics adapter here.

| | master | this branch |
|---|--:|--:|
| Slowest 5 % of growth frames | 50 and 50 ms | 50 and 50 ms |
| Slowest 5 % of frames in motion | 17 and 33 ms | 33 and 17 ms |
| Longest frame in motion | 67 and 67 ms | 67 and 67 ms |

Both fail the script's check for page errors, by one 404: the page asks for `/api/landscape/gifts`, which the script's server does not have. An earlier run of this branch, beside a gate and other jobs, also missed two time limits (growth at 133 ms); it did not repeat.

## Not measured

Speed of a whole view in the Studio. The rule adds one number for each tree and a few instructions for each leaf; the triangles are as many as before. The widened shapes store corners of their own, so a leaf's mesh holds more of them.
