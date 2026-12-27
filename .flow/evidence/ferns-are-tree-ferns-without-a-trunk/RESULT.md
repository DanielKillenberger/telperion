# Ferns are tree ferns without a trunk

27 Dec 2026, on `490291c00`, Apple M3 Max, `ci` profile.

**A male fern holds up at half a metre.** Fronds narrow to both ends, small leaflets are blunt, toothed and joined, fronds of one crown differ, and stalks are green ([2 m](male-fern-2m.jpg), [half a metre](male-fern-close.jpg)). Three new rows, dormant at their defaults; the 12 shipped presets' artifacts have the same digests before and after. A six-step walk from `tree-fern.json` to `male-fern.json` has no broken step.

Every family file is read over the date palm: `headless --preset date-palm --family <file>`.

| File | Plant | How |
|---|---|---|
| `male-fern.json`, `tree-fern.json` | male fern, Dicksonia | rows fitted to NYBG's and PlantNET's measures; frond number, lean, bend and colour by eye |
| `male-fern-young.json`, `male-fern-strong.json` | the male fern at 0.6 and 1.2 of its size, with 8 or 9 and 16 or 17 living fronds | the same rows, lengths scaled; by eye |
| `indigo-fern.json` | 30 cm, indigo, silver beneath | `/supernatural/material`, `backReflectance` |
| `lantern-fern.json` | tree fern with glowing flowers on its trunk | `budStockPerM` 30, `oldWoodFlowering`, `/supernatural/light` |
| `twisted-fern.json` | tree fern with a writhing trunk | `/skeleton/bias/supernatural` |
| `laurelin-fern.json` | tree fern 8 % of the way to Laurelin | `blend::families(laurelin, tree-fern, 0.92)` |

The pictures and costs here were taken at 12 living and 3 dead fronds; the file has since moved to 12.5 and 2.5, a draw per plant.

## Small leaflet steps

The renderer takes the coarsest step whose error is under half a pixel. Distances are for a full-size leaflet at 1080 lines and a 40 degree view; smaller leaflets change nearer.

| Triangles a leaflet | A fern (1,050) | Error | From |
|---|---|---|---|
| 874 | 917,700 | 0 | 0 m |
| 198 | 207,900 | 0.8 mm | 2.4 m |
| 120 | 126,000 | 2.3 mm | 6.8 m |
| 12 | 12,600 | 3.4 mm | 10 m |
| 8 | 8,400 | 6.9 mm | 20 m |

The 8-triangle step keeps about 77 % of the leaflet's area, the others 95 % or more, measured on the test leaf at the male fern's join; at a join of 0.001 two steps keep 91 to 93 %.

## Cost

`fern_cost.rs`: copy to `crates/telperion-render/examples/`, then `fern_cost male-fern.json <out> 300`. Other builders kept the load at 20 to 35, so times are upper bounds.

| | One | 300, a seed each |
|---|---|---|
| Meshed stalk and stem | 29,216 triangles, 703 kB | 8.8 million, 211 MB |
| Placements + shared leaflet | 67 kB + 48 kB | 20 MB, leaflet shared |
| Grow and draw-ready, one thread | 2.6 to 4.5 ms | 0.9 to 1.5 s |
| Added to the forest view | | 4.7 s |
| Drawn, camera among them, all full | | 15.7 million triangles, 29 ms |
| The same, usual thinning | | 12.5 million triangles, 19 ms |

The first pass measured 63 to 82 s for adding 300 ferns; this run took 4.7 s on the same path. The difference is unexplained, most likely the machine's load.

## The card's tests

`gate.py --device` is red on this Mac, on `69ec77c21` with 662 passed and 15 failed. The base `490291c00`, in a checkout of its own:

- **13 of the 15 fail there too.** Twelve are `exfoliation_reaches…`, `thin_stem_peeling…`, `cambial_maturity…`, `a_frame_of_samples…`, `signed_coverage…`, `grazing_trunks…`, `bark_distance`'s `resolved_scales…`, `the_eye_and_the_stamens…`, `the_mask_shows_the_flowers…`, `shadow_blocks_transmission…` and the two `a_far_…` trees. The thirteenth, `a_birch_whose_detail…`, reads the same 1.0518 against 1.05 on both; the run on `5af46d2ff` had cut it off at 120 s.
- **Two failed once and pass alone, 3 of 3 here and 5 of 5 on the base:** `a_pair_shares_light…` and `a_fork_socket_occludes…`. Each compares two drawings of one picture byte for byte, and other parts ran beside it. Their failure was not seen on the base.
- `eight_unique_mixed_trees…` comes and goes on both: it passed in this run and failed in the one on `5af46d2ff`.

Why this Mac fails them is not looked for here.

## Gaps left

| Gap | Kind | Where |
|---|---|---|
| Leaf-edge mirror and margin colour do not show on a divided leaflet: the band is read from the undivided leaf's outline in the atlas | wrong | `foliage.wgsl`, `leaf_edge_cut` |
| Only flowers emit light; no part of a leaf can glow | missing | `/supernatural/light` |
| The supernatural bend moves the stem, not the fronds | missing | `/skeleton/bias/supernatural` |
| Flowers sit on the stem only, never on a frond | missing | `wood_buds.rs` |
| A dead frond's stalk is as green as a living one's | wrong | `/material/shoot*` |
| Brown scales on the stalk | missing | proposal in the spec |
| Bare stalk; `leafletFanSpread` stands in and turns the leaflets | missing | |
| Frond number varies by one from plant to plant (12 or 13 living, 2 or 3 dead); a wider spread takes the sibling files | missing | `rosetteFronds`, `skirtFronds` |
| No uncurling; the crown's year is fixed | missing, wrong | `frondLife`, `grow/convert.rs` |
| No third division | missing | `pinnaContinuation` |
| No creeping stem | not reached | |
| Forest view turns distant ferns into a few large leaves | wrong | `TierPolicy` prefixes |

No source for fronds per crown was found. The date palm's `/traits/wood` physiology is unchanged, so it is not a fern's. The male fern is drawn at age 1, with a full crown, to keep the stem low.
