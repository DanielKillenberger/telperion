# Result: `palmate-compound-and-fan-fronds`

## Summary

`/canopy/leafletFanSpread` (wire 466) and `/canopy/leafletFanArc` (wire 467) draw the pinnate, the costapalmate and the palmate leaf by one law in `leaflet.rs`. A rosette's frond gathers its segments to the hastula and its wood axis ends there; a grown broadleaf's leaf element becomes a compound hand on its own petiole (`foliage/compound.rs`). The 12 shipped presets draw what they drew: `suite::catalogue::pins` passes with no pin or `.values` file edited.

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
| Plan and element group alike | `the_plan_groups_what_the_element_groups` | beech with `rosetteLeafCap` 0.01: plan and element equal at 7 leaflets and at 1 |

The same wood polyline carries every spread on the stills below: 2,336 curve points at spread 0 and at 1.0 (28 stations either way), 2,980 at 0.5 and 3,532 at 0.95, where the bare petiole keeps its pinnate stations below the gathered ones.

## Stills (RTX 3080, 1024×1024, 4 samples a pixel)

Rendered with `target/ci/examples/headless --preset <id> --seed <n> --family <overlay>.json --size 1024x1024`, under `flock /tmp/telperion-gpu.lock`. The overlays beside this file are the in-memory specimens; no preset file was edited. Full-size PNGs are in `/tmp/telperion-gallery/palmate-compound-and-fan-fronds/` on the build machine.

- **Fan palm** (`date-palm`, seed 1, `fan-palm-*.json`): `leafletCount = 28`, `rachisLength = 1.9`, `leafletFanArc = 300`, silver-green blades.
  - [fan-palm-whole-000-vs-095.jpg](fan-palm-whole-000-vs-095.jpg): pinnate baseline left, spread 0.95 right, same seed. The right crown is round fans on bare petioles above the skirt; the left is feather fronds.
  - [fan-palm-morph-strip.jpg](fan-palm-morph-strip.jpg): crown close up at 0.0, 0.5 and 1.0. At 0.5 the segments stand on the outer half of each axis and fan part-way.
  - [fan-palm-095-closeup-and-bare.jpg](fan-palm-095-closeup-and-bare.jpg): each frond a near-circular fan from one point; in the bare view each petiole ends where its fan stood and tapers to it.
- **Palmate-compound broadleaf** (`european-beech`, seed 3, age 30, `chestnut-*.json`): `leafletCount = 7`, `leafletFanSpread = 1.0`, `leafletFanArc = 180`, leaflet 17 cm on a 13 cm petiole.
  - [palmate-broadleaf-whole-and-closeup.jpg](palmate-broadleaf-whole-and-closeup.jpg): seven-leaflet hands on every shoot.
  - [palmate-broadleaf-morph-strip.jpg](palmate-broadleaf-morph-strip.jpg): the same branches at 0.0 (two-row tufts), 0.5 and 1.0.
  - [compound-leaf-element-morph-strip.jpg](compound-leaf-element-morph-strip.jpg): the leaf element face on, one petiole and its blades at 0.0, 0.5 and 1.0.

What the stills show that is not finished: the fan palm's petioles taper to a point at the hastula (spec, Open Questions), and a fan's segments are flat blades with no pleat of their own.

## Checks

| Check | Result |
|---|---|
| `palmate_frond_tests` (17) and the neighbouring core lib suites (catalogue, pins, rachis, rosette, establish, organs, field_fronds, skirt, frond, sweep, spray, foliage, capability, stage) | pass |
| `catalogue_identity` (8), `parameter_reference` (2), `preset_values` (5), `capability` (10) | pass |
| `generation_limit_guard` | pass, after `docs/generation-limits-inventory.json` declared one site: `compound`'s `count < 2` (a leaf of one leaflet is the simple leaf) |
| `telperion-render --lib compile_size` | pass |
| `telperion-core --no-default-features --lib` | 169 passed |
| `npm run build`, `node scripts/artifact-budgets.mjs` | pass |
| `npx vitest run` | 54 files, 557 tests passed (after `npm run render:build`; without the built render module five files cannot import it) |
| `cargo fmt --all --check` | clean |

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

**Inconclusive for the draw.** `apps/studio/trees.ts` gained two lines that give a stored tree without the new rows their dormant defaults. MergeFoundry's session browser opened the served Studio (`http://127.0.0.1:4317/`) and showed the no-adapter card; the standalone `RENDER_HEADLESS=1 node scripts/test-render.mjs` then printed `SKIP` with `webgpu found no adapters` on this host. What stands for the two lines is `tests/public-library.test.ts`, which loads a stored tree with both rows removed through `libraryTree` and its validation.

## Not verified

- `space_hash`: the branch changes no shipped tree, which the pins hold.
