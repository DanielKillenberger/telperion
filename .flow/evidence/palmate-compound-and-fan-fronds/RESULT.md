# Result: `palmate-compound-and-fan-fronds`

## Summary

`/canopy/leafletFanSpread` (wire 468) and `/canopy/leafletFanArc` (wire 469) draw the pinnate, the costapalmate and the palmate leaf by one law in `leaflet.rs`, and `/canopy/leafletTaper` (wire 470) grades a leaf's leaflets smaller toward its base. A rosette's frond gathers its segments to the hastula and its wood axis ends there; a grown broadleaf's leaf element becomes a compound leaf on its own petiole and a drawn rachis (`foliage/compound.rs`), kept at every level of detail and in both sprays, with a short stalk under each leaflet so none floats off it. The 12 shipped presets draw what they drew: `suite::catalogue::pins` passes with no pin or `.values` file edited.

One requirement was read differently from the brief, on purpose: the hastula is the rachis's **last** station, so the wood's total length does not change with the spread. The leaflet-bearing span shortens toward it and no wood passes the fan. The spec's Decision Context gives the reason.

## Measured

| Claim | Where | Number |
|---|---|---|
| Fan palm, spread 1.0, age 40: every segment base on its frond's hastula | `a_fan_palms_segments_stand_on_its_petioles_ends` | 58 fronds, worst base 8.9e-7 m off (bound 1e-5 m; brief 1e-3 m) |
| Costapalmate, spread 0.5 and 0.999: every base on its drawn axis | `a_costapalmate_palms_segments_stand_on_its_costas` | worst 8.6e-7 m off |
| Pinnate to palmate walk, one leaf, 512 steps | `the_leaf_walks_from_pinnate_to_palmate_without_a_pop` | no base past one step's run, no turn past one step's opening, at (7, 180°), (28, 300°, arch −0.4), (12, 360°, arch 0.6) |
| Whole palm walk, 8 steps, age 16 | `the_palm_walks_from_pinnate_to_fan_without_a_pop` | leaf and frond counts constant; every leaf and axis within a step's run |
| Plan boxes hold the fan | `the_plan_and_the_box_hold_every_segment_of_the_fan` | one box a segment, all matched one to one, at (1.0, age 40), (0.6, age 40), (1.0, age 12, fronds resting on the ground); no leaf packed more than 1 mm from its place |
| Spread 0 is the pinnate leaf to the bit | `at_no_spread_the_leaf_is_the_pinnate_leaf_to_the_bit` | date palm's own table (113 leaflets, arched, closed, spined) and a plain one, each also with the arc turned to 317° |
| Date palm unchanged by the arc at spread 0 | `the_date_palm_reads_no_arc_without_a_spread` | leaves, packed words and wood points equal by digest |
| 12 presets unchanged | `suite::catalogue::pins` | passes, no pin edited |
| Grown beech under 7 leaflets | `a_grown_broadleaf_carries_palmate_hands` | 4,704 sprays become 1,878 hands carrying 1.000 of the leaf area |
| Compound element | `a_shoots_leaf_is_a_palmate_hand_of_its_own_blade` | 7 blades sharing 180° (25.7° apart), one petiole, blade area 7×; the same hand on a 0.1 mm petiole and on a leaf with none |
| A whole turn is filled once | `at_a_whole_spread_the_leaflets_fan_from_the_hastula` | 7 and 2 leaflets over 360°: no two on one line, the pair opposite |
| A frond on the ground fans on it | `a_resting_frond_fans_on_the_ground` | met straight down and on a slant: 7 segments level, faces up, sharing 180° |
| Off its rails, refused by name | `a_shoots_leaf_off_its_rails_is_refused_by_name` | leaves-only build: `leafletCount` 257, 1e12 and 0.5, spread 1.5, arc 400 each answer their row's name, with leaflets grouped and with none |
| Past the machine, refused by name | `a_leaf_the_machine_cannot_hold_is_refused_with_its_bytes` | `Error::Memory`, store `compound leaf`, with its bytes |
| An arched hand is one surface | `an_arched_hands_blades_face_its_surface` | 3 leaflets over 270° at arch 0.5: every blade within 10° of the fan's surface |
| Plan and element group alike | `the_plan_groups_what_the_element_groups` | beech with `rosetteLeafCap` 0.01: plan and element equal at 7 leaflets and at 1; the planned reach holds the drawn spray at (7, 0.1 m), (3, 1.9 m) and three 4 cm leaflets on a 3 m rachis (3.37 m drawn; 3.27 m planned before review round 7's fix) |
| A taper grades the leaflets | `a_tapered_leafs_basal_leaflets_are_the_smaller` | basal pair gives up the row's share, each pair toward the tip evenly less; at 0 no leaflet is scaled |
| A small-leafed hand keeps its rachis | `a_small_leafed_hand_keeps_its_leaflets_on_its_rachis` | 2 cm leaflets drawn as the dense spray: no first leaflet stretched to the twig in the fine or the middle copies (0.107 m before review round 6's fix), petiole and rachis at every level |
| Every leaflet stands on a stalk | `every_leaflet_stands_on_a_stalk_from_its_station_into_its_blade` | spreads 0, 0.5 and 1: each of 7 stalks leaves its leaflet's base on the rachis, runs along the leaflet and ends where the outline is twice its width; drawn at every level |
| A lobed blade's stalk | `foliage::compound::tests::a_lobed_blades_stalk_ends_where_the_outline_is_first_wide_enough` | two full-depth lobes: ends at the first crossing (before 0.45 of the blade), not in the sinus at 0.5 |

The same wood polyline carries every spread on the stills below: 2,704 curve points at spread 0 and at 1.0 (36 stations either way), 3,118 at 0.25, 3,532 at 0.5, 3,946 at 0.75 and 4,268 at 0.95, where the bare petiole keeps its pinnate stations below the gathered ones.

## Stills (RTX 3080, 1024×1024, 4 samples a pixel)

**Build `ea776213291eb9bbc0581dcc332f6c7720bd483e`**, the last commit that changes production code: review round 11's two fixes on the merge of master `3df1a9bd9` (scale-conifer-sprays, #244), reviewed SHIP at round 12 at 15:48:47 CET on 15 Dec 2026. `target/ci/examples/headless` was built from it with a clean tree at 15:49:32 CET, and all 25 stills, the 4 strips and the 7 sheets below were rendered from that binary between 15:49:37 and 15:51:12 CET the same day (the stills' own times 15:49:38 to 15:50:52), after the earlier renders were moved aside. Every commit after it touches `.flow/` only. All 25 stills are byte-identical to the renders of the merge `24ff05977` (built 15:10:32, rendered 15:10:38 to 15:12:12 CET) and of `6457bded0` (built 14:54:51, rendered 14:55:37 to 14:57:11 CET), the 4 strips differ from them in no pixel (`magick compare -metric AE`: 0) and the 7 sheets are the same bytes: neither the merge nor round 11's fixes, which move a blade and size a reserve only under `scaleAppress`, change a pixel. Against the round-2 render (`b3fab4407`) the fan palm's 13 stills are byte-identical and the chestnut's 12 changed; each of those was viewed.

`stills/all.sh <out-dir>` regenerates everything from the checkout it sits in: `stills/gen.py` writes one overlay per step from the two templates into `<out-dir>`, `stills/render.sh` runs `headless --preset <id> --seed <n> --family <overlay>.json --size 1024x1024` under `flock /tmp/telperion-gpu.lock`, and `stills/components.py` counts the leaf stills' foreground components. The templates are the in-memory specimens; no preset file was edited. Full-size PNGs are in `/tmp/telperion-gallery/palmate-compound-and-fan-fronds/` on the build machine (the vetoed round-1 stills are kept apart in `round1-stale/`, round 2's in `round2-stale/`).

- **Fan palm** (`date-palm`, seed 1, `stills/fan-palm.template.json`): 36 segments over 320°, `leafletTaper = 0.3`, `rachisArch = -0.18`, 34 fronds and a skirt of 12; element `cup = 0.6`, `curl = -0.2`; `scatter = 7`, `sizeVariation = 0.12`; silver-green blades.
  - [fan-palm-whole-000-vs-095.jpg](fan-palm-whole-000-vs-095.jpg): pinnate baseline left, spread 0.95 right, same seed.
  - [fan-palm-morph-strip.jpg](fan-palm-morph-strip.jpg): crown close up at 0.00, 0.25, 0.50, 0.75 and 1.00.
  - [fan-palm-095-closeup-and-bare.jpg](fan-palm-095-closeup-and-bare.jpg): folded, drooping segments of unequal length fanning from one point; in the bare view each petiole ends where its fan stood.
  - [fan-palm-095-hastula.jpg](fan-palm-095-hastula.jpg): the hastula from below (elevation −20°) and obliquely from above (38°): every segment's base on its petiole's end.
- **Palmate-compound broadleaf** (`yoshino-cherry`, seed 3, age 45, `stills/chestnut.template.json`): 7 leaflets over 270°, `leafletTaper = 0.4`, `rachisLength = 0.16`; obovate leaflet 20 cm long, widest at 0.7, on a 3 cm petiole. The cherry's own blossom is left on.
  - [palmate-broadleaf-whole-and-closeup.jpg](palmate-broadleaf-whole-and-closeup.jpg): a broad full crown of seven-leaflet hands.
  - [palmate-broadleaf-morph-strip.jpg](palmate-broadleaf-morph-strip.jpg): the same branches at 0.00, 0.25, 0.50, 0.75 and 1.00.
  - [compound-leaf-element-morph-strip.jpg](compound-leaf-element-morph-strip.jpg): the leaf element face on at the same five steps: seven leaflets on the drawn rachis at 0.00, gathered to seven separate graded leaflets at 1.00.

What the visual QA round's veto named, and what answers it:

| Defect | Cause | Answer |
|---|---|---|
| Flat starburst fan | the specimen left `cup`, `curl`, `scatter` and `sizeVariation` at rest | those rows, and `leafletTaper`; no new code for the fold or the droop |
| Fused, overlapping leaflets at 1.00 | coplanar blades wider than their 26° share of a 180° arc | arc 270°, obovate leaflets, taper |
| Two silhouettes at 0.00 | a shoot's leaf drew no rachis (fn-309), so its leaflets stood in one tuft | R13: a straight drawn rachis with the leaflets at their stations |
| Sparse tiered crown | the beech base at age 30 | the cherry base at age 45 |
| Stale renders | stills predated the last code commit | everything re-rendered from the build above |
| Leaflets floating off the stalk (round 2) | each blade's outline is thinner than a pixel for its last millimetres | R14: a stalk under each leaflet, from its station to where the blade is twice the stalk's width |

No leaflet floats: `python3 -I stills/components.py` on the five isolated leaf stills, 8-connected, foreground more than 30 of 765 from the background colour.

| Still | Components at `17bccd85d` | Components at `6457bded0`, `24ff05977` and `ea7762132` | Foreground pixels |
|---|---|---|---|
| `chestnut-000-leaf.png` | 8 | 1 | 151,864 |
| `chestnut-025-leaf.png` | 10 | 1 | 154,627 |
| `chestnut-050-leaf.png` | 9 | 1 | 156,290 |
| `chestnut-075-leaf.png` | 14 | 1 | 156,485 |
| `chestnut-100-leaf.png` | 13 | 1 | 156,326 |

The seven leaflets stay apart at every step: each meets the leaf only through its own stalk.

What the stills show that is not finished: the fan palm's petioles taper to a point at the hastula (spec, Open Questions); a fan's segments fold as one cupped blade each, with no accordion pleat shared between neighbours; and a shoot's rachis is straight, which `rachisArch` does not bend.

## Checks

| Check | Result |
|---|---|
| `palmate_frond_tests` (21) and the neighbouring core lib suites (catalogue, pins, rachis, rosette, establish, organs, field_fronds, skirt, frond, sweep, spray, foliage, capability, stage) | pass |
| `catalogue_identity` (8), `parameter_reference` (2), `preset_values` (5), `capability` (10) | pass |
| `generation_limit_guard` | pass, after `docs/generation-limits-inventory.json` declared two sites in `compound`: `count < 2` (a leaf of one leaflet is the simple leaf) and the 40 halvings that find a stalk's reach (a root's precision) |
| `telperion-render --lib compile_size` | pass |
| `telperion-core --no-default-features --lib` | 175 passed |
| `npm run build`, `node scripts/artifact-budgets.mjs` | pass |
| `npx vitest run` | 54 files, 557 tests passed (after `npm run render:build`; without the built render module five files cannot import it) |
| `cargo fmt --all --check` | clean |

Rerun on the merged `24ff05977`: `palmate_frond_tests` 21 of 21 (one new, holding this spec's rows with #244's) and `foliage::compound`'s unit test, the core lib subset (spray, plan, foliage, catalogue, palmate, geometry_benchmark, stage, compound, scale, rachis, rosette, frond, sweep, capability) 224 of 224, `catalogue_identity` 8, `parameter_reference` 2, `preset_values` 5, both guards, the core without geometry 175, `npm run build` and the artifact budgets, `npm run typecheck`, Vitest 557 of 557, `cargo fmt --all --check`. The full gate was not rerun on this head: it stops on master's five GPU failures below.

Rerun on `ea7762132` (review round 11's fixes): the palmate and spray tests 26 of 26, two of them red on `24ff05977` first (`a_scale_sprays_sheaths_are_inside_its_reserve`: 6,136 vertices spare of 6,176 at `scaleAppress` 0.5, the store grown past its reserve; the blade-on-stalk check in `a_compound_leaf_builds_under_scale_appression_and_a_flattened_spray`: leaflet 0 1.8 mm off its stalk at 0.5), the core lib subset (foliage, spray, palmate, compound, element, leaf) 167 of 167, `catalogue_identity` 8 with the digests unchanged, both guards, the core without geometry 175, `npm run build` and the artifact budgets, `cargo fmt --all --check`. The leaf stills' components after the render: 1, 1, 1, 1, 1.

## Gate

**Not green, on five tests master fails by itself.** `telperion-heavy 8 --threads 4 -- python3 scripts/gate.py --full` on `cce372d04` ran 1,244 Rust tests: 1,239 passed and 5 failed; node 557 passed, the package check and the core without geometry passed. One failure was this change's and is fixed: `suite::geometry_benchmark::frozen_parameters_resolve_without_default_substitution` compared 13 resolved canopy rows with the frozen file's 11, and now reads the two new rows at their dormant values first, as it does `cauline` and the flower rows. After the merge of master `047db27e4` (#243), every Rust suite ran on `ac8ee269f` with the gate's nextest profile: 1,271 tests, 1,266 passed, 5 failed. The gate itself reruns its last failed set first and stops there, so it cannot reach the suites while these fail.

The five are `telperion-render` GPU tests, which CI does not run. Each was run on an export of master with its own target directory, and prints there what the merged head prints:

| Test | Master `047db27e4` and merged head | Base `23fc7cd78` |
|---|---|---|
| `forest::felling::tests::gpu::the_log_is_drawn_lying_where_the_fall_put_it` | `log: 0 left, 315 right` | fails, 301 |
| `forest::foliage_select::tests::fresh_close_view_sizes_output_without_frame_zero_clipping` | `unclamped demand=62862`, needs over 64k | fails, 63570 |
| `forest batched_forest_enforces_max_heroes_reports_memory_and_keeps_draws_low` | 15 draw calls, bound 14 | fails, 15 |
| `prefix_lod crown_coverage_is_preserved_across_prefixes` | OregonWhiteOak prefix 0.25, ratio 1.418 | fails, 1.334 |
| `thinning a_crown_of_small_leaves_draws_fewer_and_covers_the_same` | covers 0.0571 against 0.0465 | passes |

None was changed, retried or ignored here. Which merge broke each of the first four was not bisected; the fifth came with #243.

## Live harness

**Inconclusive for the draw.** `apps/studio/trees.ts` gained three lines that give a stored tree without the new rows their dormant defaults. MergeFoundry's session browser opened the served Studio (`http://127.0.0.1:4317/`) and showed the no-adapter card; the standalone `RENDER_HEADLESS=1 node scripts/test-render.mjs` then printed `SKIP` with `webgpu found no adapters` on this host. What stands for the two lines is `tests/public-library.test.ts`, which loads a stored tree with the rows removed through `libraryTree` and its validation.

## Not verified

- `space_hash`: the branch changes no shipped tree, which the pins hold.
