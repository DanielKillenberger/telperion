# Result: telperion-unreal-plugin-phase1

Always-physical limb dynamics (`R1`–`R3`), zero-panic C99 native FFI (`crates/telperion-ffi`), idiomatic Unreal Engine 5.4–5.9 C++ plugin (`plugins/unreal/Telperion/`, compiler-verified against real UE 5.9.0 via `RunUAT.sh BuildPlugin`), Linux UE5 guide (`docs/unreal-plugin.md`), and pure-stdlib Swiss Alpine LiDAR utility (`scripts/fetch-swissalti3d.py`) verified locally.

## R1–R3: Always-Physical Core Extensions (measured)

- **Bit-identity against base `8bc329a71` at stationary upright default:** Oregon white oak (`Preset::OregonWhiteOak`), age 20, 384 simulated limbs. FNV-1a over every `LimbPose` byte (little-endian floats) measured on isolated base checkout `8bc329a71f3323ad778c933374d586273e6436de` and on this branch (throwaway test, not kept):

| Case | Base `8bc329a71` | Branch |
|---|---|---|
| strength 0.75, dir 0.4, gust 0.5, 180 steps from t=1/60 | `56c93c6b0b29b8b7` | `56c93c6b0b29b8b7` |
| strength 0.30, dir 0.4, gust 0.9, 400 steps from t=1/60 | `f328d213ff818988` | `f328d213ff818988` |
| strength 0.60, dir 0.4, gust 0.2, 60 steps from t=5.0 s | `dd4e33a4defc4004` | `dd4e33a4defc4004` |

  `wind::physical_tests::r1_default_stationary_body_motion_is_bit_identical` also holds the stationary default invariant in the permanent suite. All 23/23 `wind` tests pass.
- **R1 inertial deceleration whip & rebound:** `r1_impact_deceleration_whips_upper_branches_and_rebounds_elastically` proves 90°-tilted impact deceleration whips upper branches `> 5 deg` and rebounds elastically; `r1_invalid_body_motion_is_refused_without_mutating_state` verifies refusal of zero-norm and NaN quaternions/accelerations.
- **R2 sloped terrain ground-plane contact:** `GroundPlane` fields are private behind validated `GroundPlane::new`. `r2_ground_planes_bend_underside_branches_away_from_sloped_terrain` proves penetrating underside branches bend `> 5 deg` along the plane outward normal, lift clear via unilateral geometric projection (`dist_after >= r_tip - 0.002` over 600 frames at 60 Hz with zero sustained clipping), and invalid planes are refused.
- **R3 progressive chopping, structural damage, fracture, detached isolation & regrowth:** `WindSolver` retains real per-limb curve profiles (`profile: Vec<LimbSample>`, `limb_section(limb_id, s)`, `pick_limb(local_point, allowed)`) so cut depth scales by the true cross-section radius `r(s)` and exact deformed-profile picking matches curved trunks/boughs (`trunk 0 @ 0.95 -> 0`, `bough 2 @ 0.10 -> 2`), and `WindSolver::isolate_limbs(active, cut_root)` roots detached pieces independently and truncates the struck root limb at `cut_s` so removed proximal wood behind the cut plane produces `0.0 deg` contact bend (`isolate_limbs_detaches_subtree_from_hidden_ancestors`). `r3_progressive_chopping_shudders_weakens_fractures_and_feeds_growth_session_cut`, `r3_trunk_felling_emits_trunk_fell_above_buttress_stump`, and `r3_real_curve_radius_attachment_filtering_and_no_duplicate_sever_emission` verify hit-1 shudder in calm, hit-2 flexural rigidity `EI` weakening, attachment-filtered `severed_limbs`, non-duplication across sequential sever/fell events, trunk/parent exclusion planes (`Solid::local_world_planes`) preventing trunk wipes on interior collar stubs (limb 11) while cleanly severing structural boughs (limbs 1..6) including collar strikes on limb 2 (`s = 0.00, 0.005, 0.01, 0.02`), exact `BranchSever` / `TrunkFell` `FractureEvent`s (`y >= 0.15 m` above rooted buttress stump), and direct `GrowthSession::cut(&ev.cut_region)` + post-pruning regrowth.

## R4–R5: Native C99 ABI & C++17 Verification Harness (measured)

- **Header & ABI check:** `gcc -std=c99 -Wall -Wextra -Werror -pedantic -fsyntax-only` and `g++ -std=c++17 -Wall -Wextra -Werror -pedantic -fsyntax-only` pass cleanly on `crates/telperion-ffi/include/telperion.h`. `nm -D` confirms exact 1:1 match of all 42 declared and exported symbols in `target/ci/libtelperion_ffi.so` (including `telperion_wind_limb_sample`, `telperion_wind_isolate_limbs`, and `telperion_wind_pick_limb`). All pointer-taking `extern "C"` functions are `pub unsafe extern "C" fn` with `# Safety` contracts, `telperion_params_blend` decodes both inputs before writing output (in-place alias safe), `TelperionCutRegion` carries exact `TELPERION_CUT_PLANES` half-spaces verbatim (preserving core parent/trunk exclusion planes), `TelperionLimbDamage` exposes `notch_dir`, and wood UVs convert azimuth radians to normalized circumference turns `[0, 1]`.
- **Rust FFI suite (`cargo test --profile ci -p telperion-ffi`):** 4/4 passed (460-float round-trip across all 8 catalogue presets, in-place blend aliasing test, wood UV turn range check, null-pointer/error handling, `BranchSever` cut + regrowth, `TrunkFell` cut + rooted stump mesh rebuild, and the exact S16 seed-42 age-14 oak limb-11 C ABI exclusion-plane regression preserving `> 90%` leaf area + `notch_dir` + `telperion_wind_isolate_limbs`).
- **Compiled C++17 smoke harness (`g++ -std=c++17 -Wall -Wextra -Werror ... && ./target/ci/ffi_smoke`):**
  - `[1/4] Growth & Mesh OK: age=14, wood_verts=25292, leaves=5428, capsules=21`
  - `[2/4] Chopping & Regrowth OK: hit1_shudder=30.08 deg, hit2_bend=24.35 vs intact=8.30 deg, severed_limbs=60, leaf_area 22.64 -> 33.03 m^2`
  - `[3/4] Matched-Control Terrain & Impact OK: ground_bend=6.07 vs ctrl=0.95 deg (world_up_lift=+3.553 m, clearance=2.7612 vs -0.6826 m), impact_whip=7.01 vs ctrl=1.64 deg (downward_whip=-0.115 m, rebounded to 0.23 deg)`
  - `[4/4] Teardown OK. All C++ FFI smoke assertions PASSED.`

## R6–R7: Unreal Engine 5.4–5.9 Plugin, Guide & swissALTI3D Utility

- **UE5.9 plugin compilation (`plugins/unreal/Telperion/`):** `TELPERION_REPO_ROOT="$PWD" /home/daniel/UnrealEngine/UE_5.9/Engine/Build/BatchFiles/RunUAT.sh BuildPlugin -Plugin="$PWD/plugins/unreal/Telperion/Telperion.uplugin" -Package="/tmp/telperion_ue59_pkg" -TargetPlatforms=Linux -Rocket` succeeded with **0 errors and 0 warnings** (`ExitCode=0`, Clang 20.1.8 + UHT + UBT) across all three Linux targets:
  - `UnrealEditor Linux Development` (`libUnrealEditor-TelperionRuntime.so`, `ldd` resolves `libtelperion_ffi.so` directly via `PublicRuntimeLibraryPaths` RPATH with no `LD_LIBRARY_PATH`)
  - `UnrealGame Linux Development`
  - `UnrealGame Linux Shipping`
  `plugins/unreal/Telperion/Config/FilterPlugin.ini` includes `/ThirdParty/...` so packaged plugin builds preserve staged native headers/libraries without dirtying the repo.
  The complete `UTelperionTreeComponent::FindNearestLimb` selection path (`0.01 cm` = `0.1 mm` floating-point exact deformed wood-vertex provenance match followed by `telperion_wind_pick_limb` full-profile fallback) was also verified directly against `libtelperion_ffi.so` on the seed-42 age-14 oak: 120/120 exact matches (trunk `0` across all 101 stations `s = 0.00..1.00` including `0.22` and `0.95`, `wood vert 375 -> 0`, and boughs `1..6` at `s = 0.10, 0.50, 0.80`).
- **Swiss Alpine LiDAR utility (`scripts/fetch-swissalti3d.py`):**
  - `python3 -m py_compile scripts/fetch-swissalti3d.py` passed.
  - `python3 -m unittest -v scripts/test_fetch_swissalti3d.py`: 8/8 passed (presets, uncompressed/Deflate/LZW GeoTIFF decoding, multi-tile LV95 mosaicking with independent X/Y cell spacing & `NaN` uncovered-tile masking yielding 0 trees in missing tiles, deterministic spatially uniform `max_trees` subsampling across all 4 quadrants, 16-bit PNG + UE5 Z-scale & `origin_z_cm` / `ue5_local_z_cm` math, Alpine altitude/slope classification, full export pipeline).
  - Live end-to-end verification against swisstopo STAC API (`--preset lauterbrunnen --max-tiles 2 --size 505`) mosaicked 2 real vertically stacked LZW 2 m tiles with preserved rectangular X/Y `scale_cm` (`y ≈ 2x x`) and exported `heightmap_16bit.png` + `placements.json` (`© swisstopo`).

## R8: Workspace Regression & Artifact Budget Checks (measured)

| Check | Result |
|---|---|
| `cargo fmt --all --check` | Pass |
| `cargo test --profile ci -p telperion-core --test generation_limit_guard` | 2 passed, 0 failed |
| `cargo test --profile ci -p telperion-render --lib compile_size` | 2 passed, 0 failed |
| `cargo test --profile ci -p telperion-core --lib wind` | 23 passed, 0 failed |
| `cargo test --profile ci -p telperion-core --no-default-features --lib` | 165 passed, 0 failed, 6 ignored |
| `cargo test --profile ci -p telperion-ffi` + `ffi_smoke.cpp` | 4 passed + C++ matched-control harness PASS |
| `npm run build` + `node scripts/artifact-budgets.mjs` | Pass (`dist/telperion.wasm`: 1,067,952 bytes vs 1,338,000 ceiling) |
| `npm run typecheck` | Pass |
| `npm test` (including updated `ci-key.test.mjs` & `gate.test.mjs`) | 52/52 files, 500/500 tests passed |
| `python3 -m py_compile` + `unittest` (`fetch-swissalti3d.py`) | 8/8 passed + live 2-tile Lauterbrunnen STAC mosaic pass |
| `RunUAT.sh BuildPlugin` against `/home/daniel/UnrealEngine/UE_5.9` (`Linux`) | Pass (`UnrealEditor` Dev, `UnrealGame` Dev & Shipping, 0 errors, `ExitCode=0`) |

## Cross-Family Review

- Round 1 (`427a6be973f3187f128813926feed9f48cb1b296`): 3 parallel lenses (`correctness`, `contracts`, `integration`) on Main Codex (`openai/gpt-6.3-astra`) -> `NEEDS_WORK` (15 findings; 10 resolved in `7307338d4be3b5f30fd0eff17dc8f78c75253bdb`).
- Round 2 (`7307338d4be3b5f30fd0eff17dc8f78c75253bdb`): full follow-up on Main Codex (`openai/gpt-6.3-astra`) -> `NEEDS_WORK` (6 findings: `S4`, `S7`, `S9`, `S10`, `S13`, `S16`). All 6 fixed: lossless `TELPERION_CUT_PLANES` export from `Solid::local_world_planes` (`S16`), clipped crossing capsules + `WindSolver::isolate_limbs` / `telperion_wind_isolate_limbs` (`S4`), upward-facing terrain normal + actual underside & upper-whip branches + signed world-up lift / downward whip assertions in `ffi_smoke.cpp` (`S7`), session-scoped damage restoration + preserved `notch_dir` on `TelperionLimbDamage` (`S9`), 8-segment deformed curve-profile signed bark-surface distance picker in `FindNearestLimb` (`S10`), and independent X/Y cell spacing + `NaN` missing-tile masking in `fetch-swissalti3d.py` (`S13`).
- Round 3 (`351877372fcdbded3b4b844e48a4dc9f5dc06f00`): full follow-up on Main Codex (`openai/gpt-6.3-astra`) -> `NEEDS_WORK` (3 findings: `S4`, `S10`, `S17`). All 3 fixed: truncated struck detached root geometry (`pivot`, `dir`, `inv_len`, `profile`, `pose`) at `cut_s` inside `WindSolver::isolate_limbs` / `telperion_wind_isolate_limbs` (`S4`, 0.0 deg bend for contacts behind the cut plane), exact full-profile `WindSolver::pick_limb` / `telperion_wind_pick_limb` + deformed wood-vertex provenance check in `UTelperionTreeComponent::FindNearestLimb` (`S10`), and exposed-collar advance + distal box reach in `branch_cut_solid` + unapplied-fracture guard in `UTelperionTreeComponent::HandlePendingFractures` (`S17`, limb 2 @ `0.00..0.02` cleanly severs real wood).
- Round 4 (`3a858c360d23b9ac6bf37b16016b04c0eef5901f`): full follow-up on Main Codex (`openai/gpt-6.3-astra`) -> `NEEDS_WORK` (3 findings: `S4`, `S10`, `S18`). All 3 fixed: resolve single `effective_s` once in `apply_strike` (lifting trunk stump cuts to exact `y == stump_min` and advancing branch collar cuts to exposed collar) so `FractureEvent.chord_s`, `cut_point`, descendant selection, partitioning, and `isolate_limbs` agree exactly and remove `.min(0.98)` clamp (`S4`); clear negative ground-anchor marker via `pose.dir[3].abs()` when `isolate_limbs` clears `ground_anchor` so detached parent/child collars match to `< 1e-4 m` (`S18`); restrict `FindNearestLimb` wood-vertex override to `<= 2.5 mm` (`0.25 cm`) exact vertex match so general point queries use `telperion_wind_pick_limb` (11/11 exact across complete selection path, `S10`).
- Round 5 (`6793cfd33c01302310bd4a5f718d18c62f3b75d2`): full follow-up on Main Codex (`openai/gpt-6.3-astra`) -> `NEEDS_WORK` (`S4` & `S18` resolved; 1 finding remaining: `S10`, 2.5 mm vertex override catching buried vertex 3427 1.34 mm from trunk 0 @ `s = 0.22`). Fixed by tightening `FindNearestLimb` vertex override to `0.01 cm` (`0.1 mm` floating-point coordinate-conversion tolerance), verified 120/120 exact (trunk 0 across all 101 stations `0.00..1.00`, wood vert 375, and boughs 1..6 @ `0.10, 0.50, 0.80`).
- Round 6 (`4478e5497a90a84f77cebfb40206ba5257fa4c8e`): full follow-up on Main Codex (`openai/gpt-6.3-astra`) -> `SHIP` (0 open findings).
- Round 7 (`fe3212720c59fdad4b76074e4205a965bd59d33c`): `f32` bound-endpoint snap fix for newer `master` presets -> `SHIP` (0 open findings).
- Round 8: Pending follow-up review of UE 5.9 `Telperion.uplugin` / `TelperionRuntime.Build.cs` / `docs/unreal-plugin.md` & verified `RunUAT.sh BuildPlugin` output on Main Codex (`openai/gpt-6.3-astra`).
