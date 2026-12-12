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

`contact-live.mjs` beside this file, headless Chromium on the hardware Vulkan adapter, against `npm run dev`. The MergeFoundry session browser offered no WebGPU adapter ("webgpu found no adapters"), and `npm run test:render` launches a visible window by default, so this script ran instead.

| Check | Value |
|---|---|
| Calm oak goes idle before any contact | after 25 ms |
| `frame()` keeps drawing while a contact holds | 91 busy frames in 1.5 s |
| Sampled pixels changed while held (of 24,576) | 55 |
| Idle again after release | 25.7 s |
| Sampled pixels changed after settling | 0 (exact rest) |
| Forest in calm, pixels changed by a push on tree A | 57 |
| Forest, pixels changed in the right third, where tree B stands | 0 |

The stills (`raw/rest.png`, `raw/held.png`, ignored) show the oak intact with a small change on its right flank: the sphere's centre stands about 3 m from most chords, so the `(1 − d/r)²` weight is small there.
