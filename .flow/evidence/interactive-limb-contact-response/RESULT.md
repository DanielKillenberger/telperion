# Result: interactive-limb-contact-response

Contacts push limbs through the existing spring-damper solver, in wind and in calm, per tree in the forest, from Rust, wasm and `@telperion/render`. With no contacts the solver writes the same bytes as before.

## R2: bit identity against the base commit (measured)

Oregon white oak, age 20, 384 simulated limbs. FNV-1a over every `LimbPose` byte after the steps shown, on base `efa323d19` and on the branch, from a throwaway test (not kept):

| Case | Base `efa323d19` | Branch |
|---|---|---|
| strength 0.75, gust 0.5, 180 steps from t=1/60 | `6a093b7f9b21dd9e` | `6a093b7f9b21dd9e` |
| strength 0.3, gust 0.9, 400 steps from t=1/60 | `6b16dfc53cd0c353` | `6b16dfc53cd0c353` |
| strength 0.6, gust 0.2, 60 steps from t=5 s, lag 0.37 s (warm start, forest path) | `a8c21b88beb2d41e` | `a8c21b88beb2d41e` |

The suite holds the same property without a stored hash: `no_contacts_and_unreached_contacts_leave_every_pose_bit_identical` and `a_calm_tree_with_no_contact_on_it_stays_at_its_rest_poses` (`crates/telperion-render/src/wind/contact/tests.rs`).

## R1, R3: push and spring back (measured, unit)

`a_push_bends_the_limb_it_reaches_its_children_follow_and_it_springs_back_to_rest`: the longest first-order bough's tip moves along the push, its child's collar follows, and the trunk the sphere misses stays unbent. Released, the bough overshoots rest, its swing decays to under a quarter in 8 s, and the tree settles to its exact rest bytes. `a_contact_in_wind_adds_to_the_sway_and_releases_to_it`: seven seconds after release the bough is within 2 cm of an untouched twin.

## R4: per-tree isolation (measured, unit and GPU)

- `a_world_contact_moves_only_the_tree_it_reaches` (CPU, through `local_contacts`): tree B, 26 m away and yawed 1.1 rad, keeps bytes identical to an untouched twin in wind and in calm.
- `forest_contacts_push_tree_a_and_leave_tree_b_bit_identical` (RTX hardware adapter, two `ForestRenderer`s): B's hero poses are byte-identical to the twin's while B sways.
- `in_calm_only_the_pushed_tree_opens_its_sway_in_the_shaders`: in calm only the pushed tree carries a limb range.

## R5: invalid input (measured)

`invalid_contacts_are_refused_by_name` and `an_enormous_push_stays_within_the_limb_bend_limit` (a push of 1e30 per axis keeps every bend within `1.25 × max_rad` and every pose finite). In the browser, a NaN radius and a 6-float array are both refused with the renderer's message.

## R6: live browser (measured)

The live script (`contact-live.mjs`, removed on close with the other working evidence; it is in commit `0f1024b44`) drives headless Chromium on the hardware Vulkan adapter against `npm run dev`. The MergeFoundry session browser offered no WebGPU adapter ("webgpu found no adapters"), and `npm run test:render` launches a visible window by default, so this script ran instead. It ran twice: on the first implementation, and on the reviewed code at `0f1024b44` after the round 1 and 2 fixes, which let shadows follow a calm push.

| Check | First run | Reviewed code |
|---|---|---|
| Calm oak goes idle before any contact | after 25 ms | after 36 ms |
| `frame()` keeps drawing while a contact holds | 91 busy frames in 1.5 s | 91 |
| Sampled pixels changed while held (of 24,576) | 55 | 63 |
| Idle again after release | 25.7 s | 25.7 s |
| Sampled pixels changed after settling | 0 (exact rest) | 0 |
| Forest in calm, pixels changed by a push on tree A | 57 | 126 |
| Forest, pixels changed in the right third, where tree B stands | 0 | 0 |

The only console errors in the second run were Vite's HMR websocket, refused by Chromium's local-network check. The stills (`raw/rest.png`, `raw/held.png`, ignored) show the oak intact with a small change on its right flank: the sphere's centre stands about 3 m from most chords, so the `(1 − d/r)²` weight is small there.

## Review fixes (measured, unit and GPU)

Codex (`gpt-6.3-astra`) reviewed in three rounds: NEEDS_WORK (S1 to S5), SHIP with one nit (S6), then SHIP with no findings. All six were fixed.

- S1, shadows: `the_map_is_drawn_again_when_…` covers a calm push in the single tree's sun key. `in_calm_only_the_pushed_tree_opens_its_sway_in_the_shaders` now checks that the forest shadow is reused while still and redrawn once pushed. It fails without the fix and passes with it, on the hardware adapter.
- S2 and S3, calm after wind: `wind_dropping_to_calm_resets_the_limbs_unless_a_contact_is_moving_them`. The GPU test above also moves the sun during a push and checks that the poses hold.
- S4, f64 contacts: `the_largest_world_push_on_a_turned_tree_keeps_its_poses_finite`.
- S5, the package root export: `render.test.ts`.
- S6, a still wide cascade: `only_a_pass_that_follows_motion_opens_the_sway`.

## Gate

`telperion-heavy 8 --threads 4 -- python3 scripts/gate.py --full` at `0f1024b44` was green. The test run took 231 s (budget 1,560 s): 1,331 passed, 0 failed, 53 skipped. The package check, the core without geometry and the node suite (264 tests) also passed. Both guards passed. An earlier run failed `every_shader_file_is_checked` because a shader was edited while that run was in progress; the shader compiled at the run's start no longer matched the file on disk.
