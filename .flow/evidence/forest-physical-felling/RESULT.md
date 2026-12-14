# forest-physical-felling · result

> On `master` this summary stands alone. The stills, scripts and data it names are at `aef270243` on `goal/living-forest-cinema` (PR #226), under `.flow/evidence/forest-physical-felling/`: `git show aef270243:.flow/evidence/forest-physical-felling/<file>`.

Built on `goal/living-forest-cinema` at `8f84f7d18`, on the host's RTX 3080 (Vulkan), 14 Dec 2026. The generator is untouched, so no tree's `space_hash` changes.

## What was measured

| Claim | Measured | Where |
| --- | --- | --- |
| A neighbour's limb bends more than 3 degrees, then springs back (solver alone, no device) | peak **15.73 deg**; 0.161 deg ten seconds after the tree lies | `forest::felling::tests::a_falling_tree_bends_its_neighbour_which_springs_back` |
| The same through `ForestRenderer` (`fell_tree`, `step_felling`, `set_wind_time`) on the GPU | peak **18.34 deg**; 0.011 deg at rest | `forest::felling::tests::gpu::a_felled_tree_turns_on_its_hinge_and_whips_its_neighbour` |
| The same for a streamed neighbour the fall asked for (`wanted_heroes`, `submit_hero_mesh`), under the valley's policy (Hero from 220 px, gliding in) with the neighbour under 121 px | over 3 deg (asserted), promoted to Hero during the fall; on every frame its limbs are moving the uploaded `wind_meta` carries a limb range and a limb-wind share above zero | `...::gpu::a_fall_streams_in_the_heroes_within_its_reach` |
| The neighbour's leaf area fifteen years after the dominant tree is felled, against the same forest unfelled | 53.520 m2 shaded, 69.210 m2 released: **+29.32 %**; its crown centre 0.297 m further into the clearing | `apps/landscape/landscape-competition.test.ts`, "felling a dominant tree ..." |
| First strike between 2.2 and 3.0 s, for trees of 5, 12, 24 and 45 m | inside the window for all four; energy within 3 % of `w0^2 + (3g/L)(1 - cos theta)` at every step | `...::a_fall_is_a_rod_hinged_at_its_foot_and_lands_inside_its_window` |
| The log lies on the slope it falls to | touches within 1e-6 m on grades -0.3, 0 and +0.3; the rest angle turns with the ground within 0.06 rad | `...::the_log_lies_flush_on_the_slope_it_falls_to` |
| A sapling's envelope stands clear and it comes down flat | 0.5, 0.8, 1.5 and 2.5 m: 0.108 to 0.483 m clear upright; they lie at 102.3, 106.5, 106.5 and 105.4 deg (hinged a quarter of their height up, tip on the ground) | `...::a_sapling_falls_flat_too` |
| A leaning trunk, and one that bends upright just over the cut, are sawn level | 27 deg through the cut, 0.2 m radius: every vertex of the stump's face at `cut - 1e-4`, of the butt's at `cut`, within 1e-6 m; the two rings within 1e-4 m of each other |
| A fall begun on an earlier year takes the last year's envelope when it arrives (`update_packed_tree` mid-fall) | oak felled as drawn at 4.60 m, its last year 7.55 m: the spheres press to 4.72 m before and 8.47 m after; it lies at 86.5 deg, 93.9 for the year it was cut at; tilt, speed, cut, aim and state unchanged by the arrival | `...::gpu::regrown::a_fall_takes_the_envelope_of_the_year_that_arrives_after_the_cut` | `forest::curve_arena::tests::cut::a_trunks_cut_faces_are_level_and_meet` |
| The stills' fall | grade 0.149 downhill, rest tilt 91.0 deg, neighbour peak 19.09 deg (10.64 deg by the time the tree is at 40 deg) | `...::gpu::stills::felling_stills` |

The neighbour in the deflection tests is a 20-year Oregon white oak standing `0.62 h` along the fall and `0.22 h` beside it; the bend is the largest `LimbPose.bend` of any of its limbs. The leaf-area pair is two silver birches 2.5 m apart, the dominant one eight years older, felled in forest year 17 and compared in year 32.

## Suites

All GPU runs under `flock /tmp/telperion-gpu.lock env VK_LOADER_LAYERS_DISABLE=~implicit~ WGPU_BACKEND=vulkan ... -- --test-threads=1`.

| Suite | Result |
| --- | --- |
| `cargo fmt --all --check` | clean |
| `telperion-core --test generation_limit_guard` | 2 passed |
| `telperion-render --lib compile_size` | 2 passed |
| `telperion-render --lib forest::felling` | 19 passed, 1 ignored (the stills) |
| `telperion-render --lib` (whole library, with `forest::contact`, `forest::streaming`, `forest::curve_arena`) | 315 passed, 0 failed, 5 ignored |
| `telperion-render --test forest` | 11 passed |
| `telperion-render --test forest_continuity`, `--test forest_catalogue` | 5 passed, 1 passed |
| Every shipped WGSL module in headless Chromium's compiler (`tint-compile.mjs`) | 22 modules, 0 errors |
| `npm run render:build && npm run typecheck` | clean |
| `npx vitest run apps/landscape packages/render` | 16 files, 183 tests passed |
| `npm run build && node scripts/artifact-budgets.mjs` | built; every ceiling held (`telperion.wasm` 1,069,088 of 1,338,000 bytes) |
| Live harness (`landscape.html`) | **inconclusive**: no hardware WebGPU adapter in MergeFoundry's browser or headless Chromium on this host |

## Review round 1

`gpt-6.3-astra` returned `NEEDS_WORK` on `9a7beb4c8` with seven findings. Each was fixed and has a test that fails on that commit; the failures as run there:

| Finding | Red on `9a7beb4c8` | Test |
| --- | --- | --- |
| S1 promoted neighbour draws no deflection | `0 limbs at 0` in the uploaded `wind_meta` while the limbs moved | `...::gpu::a_fall_streams_in_the_heroes_within_its_reach` |
| S2 Hero lost when felled ahead of the screen | the felled tree stayed on screen at age 10 with its worker at 14 (`expected { id: 0, age: 10 } to match { id: 0, age: 14 }`) | `landscape-competition.test.ts`, "a tree felled with its worker years ahead ..." |
| S3 sapling settles upright | `0.5 m stands -0.0917 m in the ground` | `...::a_sapling_falls_flat_too` |
| S4 leaning trunk's cut not level | a stump face vertex at 0.5154 m under a 0.6 m cut | `forest::curve_arena::tests::cut::a_trunks_cut_faces_are_level_and_meet` |
| S5 long frames lose time | four 0.5 s frames reached 0.217 rad, 120 frames of 1/60 s 0.631 rad | `...::the_fall_is_the_same_however_the_frames_divide_it` |
| S6 picking misses the bole's ends | no hit straight down the axis | `...::a_ray_from_above_meets_the_bole_at_its_end` |
| S7 stale contacts after `clear` | seven fall contacts beside the caller's one | `...::gpu::clearing_the_forest_mid_fall_leaves_no_fall_pressing` |

The stills were rendered again after S4 and looked at; the deflection numbers above did not move.

## Review round 2

All seven confirmed fixed; two regressions of the fixes found, each fixed with a test run red first.

| Finding | Red before the fix | Test |
| --- | --- | --- |
| S8 the fall keeps the previous year's geometry (renderer) | with the refit taken out, the rest angle stayed 1.638 rad (the 4.60 m tree's) against 1.510 for the 7.55 m tree that was drawn | `...::gpu::regrown::a_fall_takes_the_envelope_of_the_year_that_arrives_after_the_cut`, and `...::a_fall_refits_to_the_tree_as_it_has_grown_since_the_cut` with no device |
| S8 the handoff (growth) | the waiting last year was not in the forest when `fellTree` returned (`expected 10 to be 14`) | `landscape-competition.test.ts`, "a tree felled with its worker years ahead ...": what the forest holds when `fellTree` returns, and every update that follows |
| S9 a bent trunk's faces part | `the faces part by 0.030163735 m` on `(0,0) -> (0.5,1) -> (0.5,2)` cut at 0.6 m | `forest::curve_arena::tests::cut::a_trunks_cut_faces_are_level_and_meet` |

The handoff is proven in two halves, since no test here runs the page's growth against the Wasm renderer: the growth test shows the last year always reaches `updatePackedTree` on the index `fellTree` returned, and the renderer test shows that call refits the fall. The stills were rendered again and looked at.

## A defect the native suites could not see

The first cut-face branch in `forest_wood.wgsl` returned before the bark's screen derivatives. naga accepts that and every native test passed; Chrome's compiler refuses it (`'dpdx' must only be called from uniform control flow`), which would have left the page without wood. With no hardware adapter for the harness, it was found by compiling the dumped modules in headless Chromium on its software adapter (`tint-compile.mjs`: red on the first placement, green on the fix). `the_cut_face_branches_after_every_screen_derivative` now holds the order in the gate.

## Stills

`felling-sheet.jpg` is the four below in one sheet; each is 1280x720, rendered by `felling_stills` (`STILLS=<dir> ... forest::felling::tests::gpu::stills::felling_stills -- --ignored`). The PNGs are in the ignored `raw/`.

- `mid-fall.jpg`: the oak at 40 degrees, its crown in its neighbour's.
- `resting-log.jpg`: the log lying downhill, butt on its stump.
- `cut-face.jpg`: the stump's top and the log's butt, sapwood round the heart.
- `stump-only.jpg`: the log cleared, the stump rooted where the tree stood.

Seen in them: the stump of a 20-year oak is a plain 0.42 m post above the sunk root collar, with no buttress to speak of at that age; the lying crown's lower boughs pass into the ground rather than folding.
