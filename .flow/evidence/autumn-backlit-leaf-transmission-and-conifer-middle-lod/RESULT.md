# Autumn backlit leaf transmission and conifer middle LOD: result

Light that comes through an autumn leaf now has the leaf's autumn colour, and Norway spruce and Scots pine draw a 64-triangle shoot between their needle clusters and the 6-triangle card.

Measured on 22 Dec 2026 on an RTX 3080. "Before" is the parent of each change, on the base `1d088f3c6`.

## Light through an autumn leaf

Both shaders passed the transmission tint on raw. It now goes through `leaf_season` with the same inputs as the leaf's reflected pigment, at both of its uses: the light through the leaf and the bounce inside the canopy. `material_math.wgsl`, the generated `.ush` and the signatures of the shared leaf functions did not change.

- `crates/telperion-render/tests/backlit_season.rs` runs both shaders' own code. Its two tests failed on the base and pass now: at progress 0 and young 0 the colour is exactly the raw row, and at crimson the light is redder than green.
- Stills with the sun behind the crown, before left and after right. The maple goes from olive to crimson, the birch from lime to gold. The summer maple differs in 0 of 1,080,000 pixels.

![Season stills](season.jpg)

## The conifer level

Sixteen of the mid level's needles, each a closed three-sided spike of 4 triangles, at one width solved from the shoot itself so that surface and outline miss the fine shoot's by the same factor.

| | Norway spruce | Scots pine |
|---|---|---|
| Triangles per shoot before | 2336, 1192, 384, 6 | 3352, 2536, 840, 6 |
| Triangles per shoot after | 2336, 1192, 384, **64**, 6 | 3352, 2536, 840, **64**, 6 |
| Surface against the fine shoot | 0.917 | 1.119 |
| Outline from three sides | 0.995, 1.009, 1.171 | 0.851, 0.869, 0.970 |
| Deviation (mid, new, far) | 0.0032, 0.0054, 0.0092 | 0.0078, 0.0131, 0.0222 |
| Drawn at, 1080p | about 12 to 44 m | about 35 to 100 m |

The deviation is a choice of switch distance, the geometric mean of its neighbours', not a measured error. The images below are what justify it.

No other tree changed. The other ten presets give the same bytes for every artifact, with and without the level, at seed 3 and age 20, and the two conifers differ only in the shoot. `the_sparse_level_moves_nothing_else_a_tree_draws` pins this with values read from the code before the level.

### Eight conifers, 1080p

Three runs each, alternating. The other builder used about one CPU core meanwhile.

| View | | Triangles | Median | p95 |
|---|---|---|---|---|
| Establishing | before | 13,610,263 | 12.37 to 12.40 ms | 12.59 to 12.62 ms |
| | after | 7,981,799 | 6.85 ms, all three | 7.06 to 7.42 ms |
| Wide | before | 1,134,215 | 1.37 ms, all three | 1.39 ms |
| | after | 268,199 | 0.97 ms, all three | 0.98 to 0.99 ms |

![Eight conifers, before above and after below](eight-conifers.jpg)

### The walk

A spruce from 55 m and a pine from 110 m, both to 6 m, with the sun beside and behind the tree, straight behind it, and in front. I looked at the frames across both switches and saw no pop, thinning or darkening.

- The largest change of mean brightness between neighbouring frames, of 255: spruce 0.057 to 0.060, the same before and after. Pine 0.115 to 0.181 before and 0.123 to 0.202 after, all at 48.8 m.
- The largest mean pixel difference from the base along the walk is 4.02 of 255 on the spruce and 0.48 on the pine. Both ends of the walk are identical to the base.
- The ground shadow is identical in the four frames compared. Shadows use the coarsest level, which did not change.

![The walk](walk.jpg)

Before and after pairs. Rows: spruce with side, front and back light at 22.7 m and 28.3 m; pine the same at 46.0 m and 61.5 m.

![Forced levels](levels.jpg)

One level forced on the whole tree, at twice the pixel size. Spruce at 14 m, then pine at 34 m; in each block the finest shoot, the mid level, the new level and the card.

## Checks

- `scripts/gate.py --full` on `ad61da6f6`: exit 1, 1,502 of 1,508 tests passed.
  - One failure came from this change. `retire_bit_identity` hashes every preset's whole foliage, so the two conifers' rows had to move with the new level. They are recorded again and the test passes. The other ten presets' rows, and the conifers' curve, wood and bounds, did not move.
  - Five fail on the base `1d088f3c6` too, with the same numbers to the last digit: `bark_resolution`, `lobe_shade`, `petal_white`, `prefix_lod` and `thinning`.
  - The test run took 1,967 s against its 1,560 s budget. The same overrun is recorded for #313.
  - Package, Node, typecheck and the core without geometry pass. I did not run the whole gate again after the two rows changed.
- Artifact budgets pass and no ceiling moved. `telperion.wasm` is 1,333,274 bytes against its 1,338,000 ceiling, 3,250 more than the base.
- Live harness proof. MergeFoundry's browser has no WebGPU adapter, so the headless scripts ran on the RTX 3080.
  - Studio page, `npm run test:render`: passes. One Oregon oak timing was marked contended, and the soak was not run.
  - Landscape page, `npm run test:landscape`, as shipped: **fails on this branch and on the base with the same three messages**, first saplings after 5 s, growth p95 66.6 ms over 55, and a console 404 for `/api/landscape/gifts`, which no local server answers.
  - The same page and assertions at normal CPU priority, with a local server that answers that one route with an empty list: passes on this branch. First tree 4.4 s, growth p95 50 ms, motion p95 16.8 ms, 256 trees mature. I did not repeat this on the base.

## Limits

- **Not every conifer gains the level.** A shoot of pressed scales, like a cypress, or one flattened to a comb keeps its old levels, because spikes would misstate its surface or outline. So does a leaf with `sectionRoundness` under 0.5, which the parameter's own documentation calls no needle: every broad blade, and a flat fir or yew needle drawn that way. Those trees still step from the mid level to the 6-triangle card and cost what they did. No shipped preset has such a shoot.
- The light a leaf's surface bounces to its neighbours (`leaf_bounce` on `leaf_front`) still uses the summer pigment in autumn. It is reflected light, so it lies outside R1, and it is unchanged here.
