# Ferns are tree ferns without a trunk

27 Dec 2026, on `490291c00`, Apple M3 Max, `ci` profile.

**A male fern holds up at half a metre.** Fronds narrow to both ends, small leaflets are blunt, toothed and joined, fronds of one crown differ, and stalks are green ([2 m](male-fern-2m.jpg), [half a metre](male-fern-close.jpg)). Three new rows, dormant at their defaults; the 12 shipped presets' artifacts have the same digests before and after. A six-step walk from `tree-fern.json` to `male-fern.json` has no broken step.

Every family file is read over the date palm: `headless --preset date-palm --family <file>`.

| File | Plant | How |
|---|---|---|
| `male-fern.json`, `tree-fern.json` | male fern, Dicksonia | rows fitted to NYBG's and PlantNET's measures; frond number, lean, bend and colour by eye |
| `indigo-fern.json` | 30 cm, indigo, silver beneath | `/supernatural/material`, `backReflectance` |
| `lantern-fern.json` | tree fern with glowing flowers on its trunk | `budStockPerM` 30, `oldWoodFlowering`, `/supernatural/light` |
| `twisted-fern.json` | tree fern with a writhing trunk | `/skeleton/bias/supernatural` |
| `laurelin-fern.json` | tree fern 8 % of the way to Laurelin | `blend::families(laurelin, tree-fern, 0.92)` |

## Small leaflet steps

The renderer takes the coarsest step whose error is under half a pixel. Distances are for a full-size leaflet at 1080 lines and a 40 degree view; smaller leaflets change nearer.

| Triangles a leaflet | A fern (1,050) | Error | From |
|---|---|---|---|
| 874 | 917,700 | 0 | 0 m |
| 198 | 207,900 | 0.8 mm | 2.4 m |
| 64 | 67,200 | 4.0 mm | 12 m |
| 8 | 8,400 | 6.9 mm | 20 m |

The 8-triangle step keeps about 77 % of the leaflet's area, the others 95 % or more, measured on the test leaf.

## Cost

`fern_cost.rs`: copy to `crates/telperion-render/examples/`, then `fern_cost male-fern.json <out> 300`. Other builders kept the load at 20 to 35, so times are upper bounds.

| | One | 300, a seed each |
|---|---|---|
| Meshed stalk and stem | 29,216 triangles, 703 kB | 8.8 million, 211 MB |
| Placements + shared leaflet | 67 kB + 48 kB | 20 MB, leaflet shared |
| Grow and draw-ready, one thread | 4.5 ms | 1.3 to 1.5 s |
| Added to the forest view | | 4.7 s |
| Drawn, camera among them, all full | | 23.9 million triangles, 36 ms |
| The same, usual thinning | | 16.3 million triangles, 23 ms |

The first pass measured 63 to 82 s for adding 300 ferns; this run took 4.7 s on the same path. The difference is unexplained, most likely the machine's load.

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
| Every crown has the same number of fronds | missing | `rosetteFronds` |
| No uncurling; the crown's year is fixed | missing, wrong | `frondLife`, `grow/convert.rs` |
| No third division | missing | `pinnaContinuation` |
| No creeping stem | not reached | |
| Forest view turns distant ferns into a few large leaves | wrong | `TierPolicy` prefixes |

No source for fronds per crown was found. The date palm's `/traits/wood` physiology is unchanged, so it is not a fern's. The male fern is drawn at age 1, with a full crown, to keep the stem low.
