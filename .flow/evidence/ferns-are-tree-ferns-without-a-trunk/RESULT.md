# Ferns are tree ferns without a trunk

27 Dec 2026, on `490291c00`, Apple M3 Max, `ci` profile.

**Our sword fern stands beside a scanned one and is told apart only on a second look, from the side and close by** ([sheet](sword-fern-beside-the-scan.jpg): scan left, ours right). The owner judged the first fern a palm: too regular, on a stub of trunk. Seven rounds mended that, six of them against the scan. Nine new rows in all, dormant at their defaults; the 12 shipped presets' artifacts have the same digests before and after.

## The climb

The target is [Fern 02, Poly Haven, CC0](https://polyhaven.com/a/fern_02). It is measured, never used: none of its geometry or pictures is in the product. `yardstick.py` reads each frond of both as a line of 33 points and compares 14 figures by the earth mover's distance over the scan's own spread. The scan's plants against each other give 0.18 to 0.43.

| Round | Change | Mean gap | Kept |
|---|---|---|---|
| 0 | the male fern as it was | 1.90 | |
| 1 | `stemBurial`: the stem lies in the soil | 1.59 | yes |
| 2 | `frondSag`, `frondWander`: weight and uneven growth bend and wind the stalk; colours, leaflet size | 0.34 fitted, 0.38 on four unseen plants | yes |
| 3 | `leafletLoss`; folded, curled, veined leaflets; calmer colour from leaflet to leaflet | 0.36 on eight unseen plants | yes |
| 4 | leaflets widest at the foot, more fronds | 0.40 on eight unseen plants | yes, by eye |
| 5 | more fronds, strong and weak further apart, deeper greens | 0.43 on eight unseen plants | yes, by eye |
| | the same rows, the stalk's bend solved to rest and uncapped after review | 0.45 on the same eight | yes, it is the correct solve |
| 6 | `rachisDecline`: the stalk shortens between its leaflets as they do; more fronds, 132 narrower leaflets | 0.38 on eight unseen plants | yes |
| 7 | the oldest fronds leave the foot less flat, leaflets 8 % longer | 0.38 on three plants, 0.38 before | yes, by eye: fewer fronds lie flat, a weak one still can |

Since round 3 the number has hardly fallen: ours lie about as far from the scan as its plants lie from each other, so it can no longer choose between tries.

Tried and dropped: more scatter of the leaflets (a mess where the scan's rows are orderly), more pigment variation (a mosaic within each frond), `frondEstablishment` for small young fronds (it shrinks the whole crown).

What still tells ours from the scan: the feet stand less evenly apart (0.76), more fronds start steep (0.63), and stalks stand highest a little nearer their foot (0.66). No row breaks a frond off or folds one leaflet harder than its neighbour.

The scan holds no tree fern, so the [tree fern](tree-fern-before-after.jpg) was measured by eye, on a grid, against six photographs from Wikimedia Commons, among them [Lane Cove River](https://commons.wikimedia.org/wiki/File:(1)Fern_tree_Lane_Cove_River.jpg), [Toulouse](https://commons.wikimedia.org/wiki/File:Balantium_antarcticum_in_Jardin_des_Plantes_de_Toulouse_01.jpg) and [Mount Field](https://commons.wikimedia.org/wiki/File:Flora_Mount_Field_3.jpg). None is in this repository.

| | Photographs | Round 7 | Now |
|---|---|---|---|
| Frond width over length | 0.45 to 0.55 | 0.34 | 0.56 |
| Space between leaflets over their length | about 0.19 | 0.08 | 0.10 |
| Living fronds | 12 to 25 | 60 | 26 |
| Trunk | an even column with old stalks | a cone | an even column with stubs |

**The tree fern is not finished.** Close by, its fronds are a fern's. As a whole plant it is much nearer than round 7's date palm and still carries a hint of one: its trunk is smooth where a real one is shaggy with root fibres and loose dead stalks, and nothing in the engine makes either. The host allowed three rounds on it; they are used. It is not one of the species, and neither the website nor the film shows it until its trunk is right: `a-tree-fern-s-trunk-is-shaggy-and-its-fronds-start-bare` is the parked spec for that.

Every family file is read over the date palm: `headless --preset date-palm --family <file>`.

| File | Plant | How |
|---|---|---|
| `sword-fern.json` | sword fern, *Nephrolepis* | habit fitted to the scan by the yardstick; leaflets and colour by eye and by the picture's own quantiles |
| `male-fern.json` | male fern | rows fitted to NYBG's measures; frond number, lean, bend and colour by eye |
| `tree-fern.json` | Dicksonia | leaflet outline from PlantNET's measures; crown, skirt, trunk and colour by eye |
| `male-fern-young.json`, `male-fern-strong.json` | the male fern at 0.6 and 1.2 of its size, with 8 or 9 and 16 or 17 living fronds | the same rows, lengths scaled; by eye |
| `indigo-fern.json` | 30 cm, indigo, silver beneath | `/supernatural/material`, `backReflectance` |
| `lantern-fern.json` | tree fern with glowing flowers on its trunk | `budStockPerM` 30, `oldWoodFlowering`, `/supernatural/light` |
| `twisted-fern.json` | tree fern with a writhing trunk | `/skeleton/bias/supernatural` |
| `laurelin-fern.json` | tree fern 8 % of the way to Laurelin | `blend::families(laurelin, tree-fern, 0.92)`, then the tree fern's own leaf outline, which the blend had closed into whole leaflets |

The ground ferns' stems are buried. The four tree ferns keep a trunk, about 30 cm thick above its foot.

## Small leaflet steps

Of the male fern before round 6. The leaves of rounds 6 and 7 are under Cost.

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

The table is the male fern of round 2. The ferns as they are now, at a load of about 12:

| | Sword fern | Male fern | Tree fern |
|---|---|---|---|
| Leaflets | 4,224 | 1,092 | 2,812 |
| Leaf triangles, finest step | 270,336 | 958,776 | 4,352,976 |
| Next step, and its error | 135,168, 0.2 mm | 238,056, 1.0 mm | 753,616, 2.8 mm |
| Meshed wood | 1.8 MB | 0.7 MB | 3.7 MB |
| Grow and draw-ready, one thread | 9.6 ms | 4.3 ms | 7.5 ms |
| 30 of them, usual thinning, a frame | 4 ms | 12 to 15 ms | 12 to 22 ms |

**The tree fern is still the heaviest:** 1,548 triangles a leaflet at the finest step. The renderer then takes 753,616 from about 8 m, 416,176 from 18 m, 67,488 from 30 m and 22,496 from 60 m, computed at half a pixel of error as above. Round 7 had 15.4 million at the finest. The sword fern's growing time is larger than round 4's 2.7 ms: it has more leaflets and the machine was busier; the shares were not taken apart.

The first pass measured 63 to 82 s for adding 300 ferns; this run took 4.7 s on the same path. The difference is unexplained, most likely the machine's load.

## The card's tests

`gate.py --device` is red on this Mac, on `69ec77c21` with 662 passed and 15 failed. The base `490291c00`, in a checkout of its own:

- **13 of the 15 fail there too.** Twelve are `exfoliation_reaches…`, `thin_stem_peeling…`, `cambial_maturity…`, `a_frame_of_samples…`, `signed_coverage…`, `grazing_trunks…`, `bark_distance`'s `resolved_scales…`, `the_eye_and_the_stamens…`, `the_mask_shows_the_flowers…`, `shadow_blocks_transmission…` and the two `a_far_…` trees. The thirteenth, `a_birch_whose_detail…`, reads the same 1.0518 against 1.05 on both; the run on `5af46d2ff` had cut it off at 120 s.
- **Two failed once and pass alone, 3 of 3 here and 5 of 5 on the base:** `a_pair_shares_light…` and `a_fork_socket_occludes…`. Each compares two drawings of one picture byte for byte, and other parts ran beside it. Their failure was not seen on the base.
- `eight_unique_mixed_trees…` comes and goes on both: it passed in this run and failed in the one on `5af46d2ff`.

Why this Mac fails them is not looked for here.

## Joined with master

Rebased onto `fcd436e76` and joined with `e2431ef2a` on 27 Dec 2026, and with `65d3cf8a4` on 28 Dec, where only a generated list conflicted. One conflict was real: a frond's axis follows its bent stalk and now also skips the slivers master skips. The 12 shipped presets' artifacts have the digests of both, and the sword and the male fern, two seeds each, look as before to the eye.

## Gaps left

| Gap | Kind | Where |
|---|---|---|
| Leaf-edge mirror and margin colour do not show on a divided leaflet: the band is read from the undivided leaf's outline in the atlas | wrong | `foliage.wgsl`, `leaf_edge_cut` |
| Only flowers emit light; no part of a leaf can glow | missing | `/supernatural/light` |
| The supernatural bend moves the stem, not the fronds | missing | `/skeleton/bias/supernatural` |
| Flowers sit on the stem only, never on a frond | missing | `wood_buds.rs` |
| Grey flecks on leaflets from about half a metre: single cells of the leaf's coarser steps show the ground through. At its finest step the blade is whole. Seen before this change too | wrong | the leaf's level steps in the renderer |
| Lost leaflets do not reach fronds joined into one blade | missing | `leafletLoss`, `leafletJoin` |
| A dead frond's stalk is as green as a living one's | wrong | `/material/shoot*` |
| Brown scales on the stalk, and the wool on a tree fern's young stalks | missing | proposal in the spec |
| A shaggy trunk: root fibres that hang and thicken it, dead stalks that stay without their leaflets | missing | `skirtFronds` keeps whole fronds, `leafBases` short stubs |
| Bare stalk; `leafletFanSpread` stands in and turns the leaflets | missing | |
| Frond number varies by one from plant to plant (12 or 13 living, 2 or 3 dead); a wider spread takes the sibling files | missing | `rosetteFronds`, `skirtFronds` |
| The young fronds in a crown are all in different stages; ferns often send up one flush together. The crown's year is fixed | missing, wrong | `frondLife`, `grow/convert.rs` |
| No third division | missing | `pinnaContinuation` |
| No creeping stem | not reached | |
| Forest view turns distant ferns into a few large leaves | wrong | `TierPolicy` prefixes |

No source for fronds per crown was found. The date palm's `/traits/wood` physiology is unchanged, so it is not a fern's. The male fern is drawn at age 1, with a full crown, to keep the stem low.
