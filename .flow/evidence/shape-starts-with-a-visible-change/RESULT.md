# How much does each Shape control change the tree?

## Method

Using the Studio build for aa7bc273f, open the first eight recipes in
`OPENING_KEYS` (o01, o26, o19, o25, o32, o17, o38, o06) and the defaults for
Japanese maple, European beech, Norway spruce and weeping willow. Keep each
seed and age, restore the original recipe before each edit and use the
existing single-row setter. Use a quarter of the slider span each way from
the original value, clipped to the ends. For numeric fields without sliders
use the admitted interval. Use the exact step before slider rounding, round
counts and skip directions already at their limit. Test the green channel of
each colour ±0.25 and switch Supernatural on from off. Fantasy rows are
measured with the original switch off. The final three rows are outside
the group for comparison. Step age and maximum annual shoot growth by 25%
of their starting values, age to whole years, and apical control by 0.25.

Use `WebStudioWorker.glimpse` for height H, crown width W (the greater of
the two horizontal foliage spans) and retained foliage instances, excluding
flowers. Draw the same recipe via `build`, `submitStudio` and `shoot` after
the stage reports it has shown the tree. Counted leaves agree with all
779 draws, including 12 original trees and 12 repeats. A bare tree has no
foliage span, so that width is omitted.

Frame each tree in the same square at Dusk, wind off, no figure. Reduce
512 px to 320 px, then to 96 px before comparing uncompressed RGB pixels.
Count a pixel if either picture has (R ≥ 65 or G ≥ 80) and 7R + G ≥ 5B + 40
there, to favour the lit tree over ground and sky. Picture is the percentage
of those pixels that changed by at least 24/255 in any channel. All baseline
repeats scored zero. The last column counts trees reaching 20% in either
direction. This is a proxy for a visible change. Moving fine branches or
changing framing can score highly with little difference in overall size.

Values are medians of the per-tree percentages, signed changes for H, W
and leaves. Each n counts edits available in that direction. A dash means
no measurement. Values smaller than 0.05% round to zero.

| Control | ↓ n | Picture | H | W | Leaves | ↑ n | Picture | H | W | Leaves | ≥20% either |
|:--|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| Average side buds per flush | 11 | 70.7 | 7.8 | -0.3 | -9.6 | 11 | 68.9 | -5.6 | -2.5 | 3.0 | 11/12 |
| Droop under weight | 12 | 44.3 | 0.6 | -3.1 | -0.5 | 11 | 58.3 | -0.8 | 2.4 | 1.1 | 12/12 |
| Angle between buds | 12 | 54.6 | -0.3 | 0 | -0.1 | 12 | 52.4 | 0.1 | 0.3 | 0.1 | 11/12 |
| Branch angle | 12 | 65.1 | -0.5 | -1.6 | -4.1 | 12 | 45.7 | 0 | 0.1 | 0 | 10/12 |
| Height potential | 12 | 49.2 | -2.6 | -5.1 | -11.5 | 11 | 33.7 | 1.0 | 4.1 | 4.4 | 10/12 |
| New shoot radius | 12 | 43.9 | 0.5 | -1.3 | -0.8 | 11 | 51.0 | -1.1 | 2.5 | 1.0 | 12/12 |
| Shoot bend | 12 | 54.5 | 0.2 | 0.5 | 0.8 | 10 | 44.5 | -0.3 | 0 | -0.4 | 10/12 |
| Width at the roots | 12 | 0.1 | 0 | 0 | 0 | 12 | 1.1 | 0 | 0 | 0 | 0/12 |
| Roughness | 12 | 0 | 0 | 0 | 0 | 12 | 0 | 0 | 0 | 0 | 0/12 |
| Furrows | 9 | 0 | 0 | 0 | 0 | 10 | 0 | 0 | 0 | 0 | 0/12 |
| Vertical ridges | 1 | 0 | 0 | 0 | 0 | 12 | 0 | 0 | 0 | 0 | 0/12 |
| Spiral grain | 12 | 0 | 0 | 0 | 0 | 12 | 0 | 0 | 0 | 0 | 0/12 |
| Leaf size | 12 | 71.4 | -0.5 | -5.1 | -100.0 | 12 | 0 | 0 | 0 | 0 | 10/12 |
| Leaf color | 9 | 37.0 | 0 | 0 | 0 | 12 | 58.3 | 0 | 0 | 0 | 10/12 |
| Translucency | 12 | 0 | 0 | 0 | 0 | 12 | 0 | 0 | 0 | 0 | 0/12 |
| Flowering | 1 | 29.0 | 0 | 0 | 0 | 12 | 0 | 0 | 0 | 0 | 1/12 |
| Side bud flowering | 2 | 82.5 | 0 | 0 | 0 | 12 | 2.7 | 0 | 0 | 0 | 3/12 |
| Flowers at leaf bases | 2 | 0 | 0 | 0 | 0 | 12 | 0 | 0 | 0 | 0 | 0/12 |
| Flowers per cluster | 5 | 0 | 0 | 0 | 0 | 12 | 0 | 0 | 0 | 0 | 2/12 |
| Stalk length | 12 | 0 | 0 | 0 | 0 | 12 | 0 | 0 | 0 | 0 | 0/12 |
| Cluster variety | 3 | 0 | 0 | 0 | 0 | 12 | 0 | 0 | 0 | 0 | 0/12 |
| Stalk branching | 0 | – | – | – | – | 12 | 0 | 0 | 0 | 0 | 0/12 |
| Bloom opening | 12 | 0 | 0 | 0 | 0 | 12 | 0 | 0 | 0 | 0 | 0/12 |
| Old wood flowering | 0 | – | – | – | – | 12 | 0 | 0 | 0 | 0 | 0/12 |
| Fruit set | 0 | – | – | – | – | 12 | 0 | 0 | 0 | 0 | 0/12 |
| Time since flowering | 0 | – | – | – | – | 12 | 60.8 | 0 | -0.3 | -0.4 | 7/12 |
| Fruit radius | 12 | 0 | 0 | 0 | 0 | 12 | 0 | 0 | 0 | 0 | 0/12 |
| Fruit length to width | 12 | 0 | 0 | 0 | 0 | 12 | 0 | 0 | 0 | 0 | 0/12 |
| Ripe fruit | 12 | 0 | 0 | 0 | 0 | 12 | 0 | 0 | 0 | 0 | 0/12 |
| Skin roughness | 12 | 0 | 0 | 0 | 0 | 12 | 0 | 0 | 0 | 0 | 0/12 |
| Petal length | 12 | 0 | 0 | 0 | 0 | 12 | 0 | 0 | 0 | 0 | 2/12 |
| Supernatural | 0 | – | – | – | – | 12 | 0 | 0 | 0 | 0 | 0/12 |
| Giant scale | 12 | 0 | 0 | 0 | 0 | 12 | 0 | 0 | 0 | 0 | 0/12 |
| Mirror sheen | 0 | – | – | – | – | 12 | 0 | 0 | 0 | 0 | 0/12 |
| Shimmering edges | 0 | – | – | – | – | 12 | 0 | 0 | 0 | 0 | 0/12 |
| Age | 12 | 70.5 | -18.1 | -15.1 | -33.7 | 12 | 62.7 | 15.7 | 13.3 | 34.1 | 12/12 |
| Maximum annual shoot growth | 12 | 63.7 | -5.7 | -6.1 | -4.7 | 12 | 54.5 | 4.1 | 7.2 | 3.2 | 12/12 |
| Apical control | 12 | 65.1 | -3.7 | 1.1 | 7.4 | 12 | 68.2 | 6.0 | -10.9 | -18.0 | 11/12 |

## Decision

Start with the existing Branches group, then Crown with Branch angle
before Height potential. In the pictures, side buds redistributed enough
growth to change both the outline and the density of most crowns. Moving
down to zero stripped four trees to little more than their leaders, while
the spruce changed less than the picture threshold. Droop lifted and
lowered the boughs. The angle between buds changed the arrangement of
branches more than the size of the tree.

The height scale is a hydraulic potential. Raising it gave only 1.0%
median height gain, though two trees gained at least 10%. More annual
shoot growth gave 4.1%, stronger apical control 6.0% and more age 15.7%.
Nine of twelve trees grew at least 10% taller with age. Age is the most
useful suggestion here, without promising that every mature tree grows
taller. The table and proposed order went out before implementation.

## Verification

In an uncut 1280 × 900 WebGPU visit, opened o01 at age 56, set Average
side buds per flush from 4.04 to 1 and opened More like this. The changed
tree returned to its place on the sheet. The height readout moved from
10.7 to 12.8 m. The same one-row change in the grower measured 11.18 to
15.69 m crown width. Reviewed all 299 captured frames.

Inspected the open panel and the height hint at 1280 × 900, 390 × 844
and 375 × 812 in headless Chromium. The hint fit on one line on all three.
The phone sizes were emulated. axe reported no findings in the open panel
at those sizes. The order check in `tests/browser/studio-address.mjs`
failed against the previous panel and passed after reordering. The two
focused return and library checks passed too, as did `tsc --noEmit`.

After the wording change, repeated the visit and checked all 333 frames.
The first label is now Side buds, with Average side buds per flush in
its explanation. Branch droop and Angle between buds follow. The focused
browser case checked this order, the first explanation and both hint
references. All 36 Studio unit cases passed with the hint outside the
control ID prefix.
