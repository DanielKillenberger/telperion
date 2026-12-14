# Result: telperion-unreal-plugin-phase1

Always-physical limb dynamics (`R1`–`R3`), zero-panic C99 native FFI (`crates/telperion-ffi`), idiomatic Unreal Engine 5.4/5.5 C++ plugin (`plugins/unreal/Telperion/`), Linux UE5 guide (`docs/unreal-plugin.md`), and pure-stdlib Swiss Alpine LiDAR utility (`scripts/fetch-swissalti3d.py`) verified locally.

## R1–R3: Always-Physical Core Extensions (measured)

- **Bit-identity at stationary upright default:** `wind::physical_tests::r1_default_stationary_body_motion_is_bit_identical` confirms `LimbPose` bytes over 180 frames match the unmodified solver bit-for-bit when `BodyMotion` is default stationary upright. All pre-existing `wind::tests` and `wind::contact::tests` pass unchanged (21/21 wind tests pass).
- **R1 inertial deceleration whip & rebound:** `r1_impact_deceleration_whips_upper_branches_and_rebounds_elastically` proves 90°-tilted impact deceleration whips upper branches `> 5 deg` and rebounds elastically; `r1_invalid_body_motion_is_refused_without_mutating_state` verifies refusal of zero-norm and NaN quaternions/accelerations.
- **R2 sloped terrain ground-plane contact:** `r2_ground_planes_bend_underside_branches_away_from_sloped_terrain` proves penetrating underside branches bend `> 5 deg` along the plane outward normal and invalid planes are refused.
- **R3 progressive chopping, stiffness weakening, fracture & regrowth:** `r3_progressive_chopping_shudders_weakens_fractures_and_feeds_growth_session_cut` and `r3_trunk_felling_emits_trunk_fell_above_buttress_stump` verify hit-1 shudder in calm, hit-2 flexural rigidity `EI` weakening, exact `BranchSever` / `TrunkFell` `FractureEvent`s (trunk cut plane `y >= 0.15 m` above rooted buttress stump), and direct `GrowthSession::cut(&ev.cut_region)` + post-pruning regrowth.

## R4–R5: Native C99 ABI & C++17 Verification Harness (measured)

- **Header & ABI check:** `gcc -std=c99 -Wall -Wextra -Werror -pedantic -fsyntax-only` and `g++ -std=c++20 -Wall -Wextra -Werror -pedantic -fsyntax-only` pass cleanly on `crates/telperion-ffi/include/telperion.h`. `nm -D` confirms exact 1:1 match of all 39 declared and exported symbols in `target/ci/libtelperion_ffi.so`.
- **Rust FFI suite (`cargo test --profile ci -p telperion-ffi`):** 3/3 passed (including 460-float round-trip through `telperion_session_create` across all 8 catalogue presets, null-pointer/error handling, `BranchSever` cut + regrowth, and `TrunkFell` cut + rooted stump mesh rebuild).
- **Compiled C++17 smoke harness (`g++ -std=c++17 -Wall -Wextra -Werror ... && ./target/ci/ffi_smoke`):**
  - `[1/4] Growth & Mesh OK: age=14, wood_verts=25292, leaves=5428, capsules=21`
  - `[2/4] Chopping & Regrowth OK: hit1_shudder=30.08 deg, hit2_bend=24.35 vs intact=8.30 deg, severed_limbs=69, leaf_area 22.77 -> 33.12 m^2`
  - `[3/4] Fallen Terrain & Impact Whip OK: underside_bend=24.35 deg, upper_whip=82.36 deg`
  - `[4/4] Teardown OK. All C++ FFI smoke assertions PASSED.`

## R6–R7: Unreal Engine 5.4/5.5 Plugin, Guide & swissALTI3D Utility

- **UE5 plugin (`plugins/unreal/Telperion/`):** `Telperion.uplugin` JSON validated; UE5 is not installed on this build host, so UE5 plugin C++ sources (`TelperionRuntime.Build.cs`, `TelperionCoords.h`, `TelperionFFIWrappers.h`, `TelperionSubsystem`, `UTelperionTreeComponent`, `ATelperionTreeActor`) are verified by inspection and cross-family review rather than UBT compilation.
- **Swiss Alpine LiDAR utility (`scripts/fetch-swissalti3d.py`):**
  - `python3 -m py_compile scripts/fetch-swissalti3d.py` passed.
  - `python3 -m unittest -v scripts/test_fetch_swissalti3d.py`: 6/6 passed (presets, uncompressed/Deflate/LZW GeoTIFF decoding, 16-bit PNG + UE5 Z-scale math, Alpine altitude/slope classification, full export pipeline).
  - Live end-to-end verification against swisstopo STAC API (`--preset lauterbrunnen --size 505`) downloaded real LZW 2 m tile `swissalti3d_2019_2634-1158_2_2056_5728.tif` (1,589.15–2,151.64 m a.s.l.) and exported `heightmap_16bit.png` (470 KB) + `placements.json` (1,200 ecologically placed `norway-spruce` trees, `© swisstopo`).

## R8: Workspace Regression & Artifact Budget Checks (measured)

| Check | Result |
|---|---|
| `cargo fmt --all --check` | Pass |
| `cargo test --profile ci -p telperion-core --test generation_limit_guard` | 2 passed, 0 failed |
| `cargo test --profile ci -p telperion-render --lib compile_size` | 2 passed, 0 failed |
| `cargo nextest run --cargo-profile ci -p telperion-core -j 4` | 636 passed, 0 failed, 42 ignored |
| `cargo test --profile ci -p telperion-core --no-default-features --lib` | 165 passed, 0 failed, 6 ignored |
| `cargo test --profile ci -p telperion-ffi` + `ffi_smoke.cpp` | 3 passed + C++ harness PASS |
| `npm run build` + `node scripts/artifact-budgets.mjs` | Pass (`dist/telperion.wasm`: 1,065,660 bytes vs 1,338,000 ceiling) |
| `npm run typecheck` | Pass |
| `npm test` (including updated `ci-key.test.mjs` & `gate.test.mjs`) | 52/52 files, 500/500 tests passed |
| `python3 -m py_compile` + `unittest` (`fetch-swissalti3d.py`) | 6/6 passed + live Lauterbrunnen STAC test pass |

## Cross-Family Review

Pending Main Codex (`gpt-6.3-astra`) review.
