# Continuous Intra-Year Foliage and Shoot Expansion

## Problem

When a living Telperion tree grows interactively year-by-year in Unreal Engine 5.9 (`StepGrowthYearOnly` + `FinalizeGrowthMesh`), every integer year boundary (`Age N-1 -> Age N`) snaps instantaneously:
1. Newly born leaves (`birth_year == N` shoots and newly added spray slots) appear at 100% scale on a single frame.
2. Self-shaded / shed leaves present at Year `N-1` but absent at Year `N` vanish on a single frame.
3. Newly elongated shoots (`birth_year == N` wood) snap to full length on a single frame, and retained leaves snap to their newly sagged Year `N` positions.

Independent frame-by-frame QA (`s-1882`, Round 3) measured an average 1.12 percentage-point red maple pixel jump on annual update frames (~13× larger than intervening frames) even with 1-year staggered steps (`f31->32: 7.19%->8.96%`, `f109->110: 23.55%->22.09%`, `f121->122: 22.10%->24.16%`).

## Botanical and Design Principles

- **Zero new species parameters:** Intra-year expansion is driven purely by the continuous botanical age clock `GrowthProgress` in `[0.0, 1.0]` within the committed year, defaulting to `1.0` (`GrowthFold = 0.0`) so mature/static trees are 100% dormant and unchanged.
- **One pipeline:** Deterministic per-leaf botanical identity keys (`key_mix(b.seg_key, TAG_LEAF, slot, 0)`), per-leaf new-flush bud-origin positions, and per-wood-vertex new-year shoot collapse vectors are computed directly in `telperion-core` from the single grower (`arena.segs[i].birth_year` and `CarriedBearer`), never duplicated outside the pipeline.
- **O(1) GPU real-time evaluation:** Advancing `GrowthProgress` from `0.0 -> 1.0` across any number of frames (`6`, `15`, `30`, `60+` frames per year) updates only GPU material scalars (`SetGrowthProgress(float)` in `< 0.1 ms` CPU, `0` CPU mesh rebuilds, `0` BLAS rebuilds, `0` per-frame allocations).

## Architecture

### 1. Core (`crates/telperion-core`) — Minimal Wasm-Safe Growth Metadata
- Preserve `dist/telperion.wasm <= 1,338,000 B` (zero extra bytes/allocations on default `drawn` / Wasm paths).
- On the rigged full-phenology path (`GrowthSession::mesh_with_detail_full_phenology`, or an additive sibling metadata return on `GrowthSession`), emit lockstep growth-transition metadata for the committed year `age`:
  1. **Per-leaf growth metadata (lockstep with `built.foliage.instances`):**
     - `leaf_keys: Vec<u64>` — deterministic botanical identity key per leaf instance (`key_mix(b.seg_key, TAG_LEAF, slot as u64, 0)` for carried crowns; deterministic hash fallback for non-carried rosette/frond paths so every leaf has a stable cross-year identity).
     - `leaf_bud_origins: Vec<[f32; 3]>` — for leaves born on `birth_year == age` wood, the Telperion-space position of the shoot's ancestor bud junction (the distal position of the first ancestor segment with `birth_year < age`, or root collar for `age == 1`); for `birth_year < age` bearers, the leaf's own rest position (so `bud_origin - pos == 0`).
     - `leaf_is_new_flush: Vec<u8>` (`0` or `1`) and `leaf_emergence_order: Vec<f32>` (`[0, 1]`, acropetal position along the new shoot blended with deterministic hash jitter so buds unfold smoothly from base to tip).
  2. **Per-wood-vertex new-year shoot collapse deltas (lockstep with flattened wood surface vertices, before/after LOD0 relief mapping):**
     - For every wood vertex belonging to a segment/node with `birth_year == age` (excluding the root collar when `age == 0`), compute `collapse_delta = ancestor_bud_pos - rest_pos` in Telperion meters, where `ancestor_bud_pos` is the tip of the nearest ancestor segment with `birth_year < age` (so chained same-year shoots collapse cleanly to the same prior-year bud junction without cracking or detaching!).
     - For every wood vertex with `birth_year < age`, `collapse_delta = [0.0, 0.0, 0.0]`.
- Existing mature builds (`GrowthProgress = 1.0`) and `SeasonPose::summer()` outputs remain byte-identical on all existing paths.

### 2. Native FFI (`crates/telperion-ffi`) — Strictly Additive C ABI
- Add zero-breaking-change views in `crates/telperion-ffi/include/telperion.h` and `crates/telperion-ffi/src/mesh.rs`:
  - `TelperionFoliageGrowthView`: `leaf_count`, `const uint64_t* keys`, `const float* bud_origins` (3 floats/leaf in Telperion meters), `const uint8_t* is_new_flush`, `const float* emergence_order`.
  - `TelperionWoodGrowthView`: `vertex_count`, `const float* collapse_deltas` (3 floats/vertex in Telperion meters).
  - Query functions: `telperion_mesh_foliage_growth(mesh, out_view)` and `telperion_mesh_wood_growth(mesh, out_view)`.
- If LOD0 bark relief subdivision runs on a growing tree (`wood_coarse` vs `primary_wood`), interpolate/propagate `collapse_deltas` consistently onto the subdivided LOD0 wood vertices as well.

### 3. Unreal Engine 5.9 Plugin & Shaders (`plugins/unreal/Telperion`)
- **Per-Instance Leaf CustomData & Bark Vertex Channels:**
  - Extend `LeafInstances` `PerInstanceCustomData` cleanly from 6 floats to 10 floats (`[0] LimbId, [1..3] RestPivotUE, [4] SkyVis, [5] AxisSeed/-1, [6] GrowthCohort, [7..9] GrowthDeltaUE.XYZ` in cm). Default values `[6]=0.0, [7..9]=0.0` are 100% dormant for static/mature trees.
  - Pack wood `CollapseDeltaUE` (cm) into unused wood static-mesh UV channels (`UV5.y = delta.x`, `UV6.x = delta.y`, `UV6.y = delta.z`, or `UV6`/`UV7`, all `0.0` when `birth_year < age`).
- **O(1) GPU Material Evaluation (`TelperionDefaultMaterials.cpp` + recooked `.uasset`s):**
  - Reuse unused `SeasonLeafParams.z` as `GrowthFold = clamp(1.0 - GrowthProgress, 0.0, 1.0)` (default `0.0` = fully grown, 100% backward-compatible with `FLinearColor(1, 1, 0, 0)`!).
  - Add scalar parameter `BarkGrowthFold` (default `0.0`) on `M_TelperionDefaultBark`.
  - **Foliage Vertex WPO & OpacityMask:**
    - Let `u = 1.0 - GrowthFold`.
    - When `GrowthFold <= 0.0001`: `growthScale = (GrowthCohort < -0.001) ? 0.0 : 1.0`, `pivotShift = 0` (completely dormant fast path!).
    - When `GrowthFold > 0.0001`:
      - **Retained (`abs(GrowthCohort) < 0.001`):** `growthScale = 1.0`, `pivotShift = GrowthDeltaUE * smoothstep(0.0, 1.0, GrowthFold)` (smoothly glides from exact Year `N-1` position `P_{N-1}` to Year `N` position `P_N`!).
      - **Emerging (`GrowthCohort > 0.001`):** `stagger = saturate(GrowthCohort)` maps to sub-window `[0.0 + 0.35 * stagger, 0.65 + 0.35 * stagger]`; `growthScale = smoothstep(lo, hi, u)` (`0.0` at `u = 0` -> `1.0` at `u = 1`), `pivotShift = GrowthDeltaUE * smoothstep(0.0, 1.0, 1.0 - smoothstep(0.0, 0.85, u))` (rides smoothly outward from parent bud while unfurling!).
      - **Shedding (`GrowthCohort < -0.001`):** `stagger = saturate(-GrowthCohort)` maps to sub-window `[0.0 + 0.35 * stagger, 0.65 + 0.35 * stagger]`; `growthScale = 1.0 - smoothstep(lo, hi, u)` (`1.0` at `u = 0` -> `0.0` at `u = 1`), `pivotShift = 0`.
    - Apply `pivotShift` to `LeafPivot` BEFORE wind/twig-flex/PR #310 clearance (so wind & live collider clearance keep working cleanly during growth!), and multiply `seasonScale *= growthScale` in both WPO and `OpacityMask` (collapsing blades with `growthScale <= 0.001` to `defPivot` and masking to `0.0`).
  - **Wood Vertex WPO (`M_TelperionDefaultBark`):**
    - When `BarkGrowthFold > 0.0001`: `float woodFold = smoothstep(0.0, 1.0, 1.0 - smoothstep(0.0, 0.85, 1.0 - BarkGrowthFold));` shift `LocalPos += CollapseDeltaUE * woodFold` BEFORE limb-pose/twig-flex/clearance evaluation!
    - Also collapse new-shoot vertex cross-section cleanly toward the bud axis when `woodFold -> 1.0` (since every ring vertex on a new shoot collapses to the exact same `ancestor_bud_pos`, the cross-section automatically shrinks smoothly to a point at the bud junction!).
- **Component API & Exact Cross-Year Diff (`UTelperionTreeComponent`):**
  - Add Blueprint-callable `SetGrowthProgress(float Progress)` (clamped `[0.0, 1.0]`, default `1.0`, updates `SeasonLeafParams.z` and `BarkGrowthFold` on active MIDs in O(1), `< 0.1 ms` CPU, zero rebuilds).
  - Add `UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Growth") bool bEnableIntraYearGrowthTransition = false;` (or automatically active whenever `FinalizeGrowthMesh(bFastGrowthStep)` runs from a prior age `N-1` -> `N` with `N == N_prev + 1`, and cleared via `ClearGrowthTransition()` or automatically once `GrowthProgress` is not used on static trees!).
  - Maintain a compact previous-year leaf snapshot (`Key -> {RestTransformUE, RestPivotUE, LimbId, SkyVis, AxisSeed}`) ONLY while transitioning between consecutive ages (`Age N-1 -> Age N`).
  - On `FinalizeGrowthMesh` transitioning from `Age N-1 -> Age N`:
    - Build hash map of Year `N-1` leaves by `uint64 Key`.
    - For each Year `N` leaf:
      - If `Key` found in Year `N-1` snapshot AND `!is_new_flush`: **Retained** (`GrowthCohort = 0.0`, `GrowthDeltaUE = PrevPivotUE - CurrPivotUE`).
      - Else: **Emerging** (`GrowthCohort = +FMath::Lerp(0.05f, 1.0f, emergence_order)`, `GrowthDeltaUE = BudOriginUE - CurrPivotUE`).
    - For each Year `N-1` leaf whose `Key` is NOT in Year `N`:
      - Append as **Shedding** (`RestTransformUE = Prev.RestTransformUE`, `LimbId` clamped/mapped safely to valid limb range `[0, PoseCount-1]`, `GrowthCohort = -FMath::Lerp(0.05f, 1.0f, stable_hash(Key))`, `GrowthDeltaUE = FVector::ZeroVector`).
    - Immediately set `GrowthProgress = 0.0f` (`GrowthFold = 1.0f`) on the swap frame when a transition snapshot was applied, so the swap frame `Year N, Progress = 0.0` is $C^0$-continuous with `Year N-1, Progress = 1.0`! (When `FinalizeGrowthMesh` runs with no prior snapshot — e.g. initial build or `bEnableIntraYearGrowthTransition == false` — keep `GrowthProgress = 1.0f`, `GrowthFold = 0.0f`, zero shedding instances, 100% identical to `master`!)
  - Recook all four UE 5.9 default `.uasset` materials (`M_TelperionDefaultBark`, `M_TelperionDefaultFoliage`, `M_TelperionDefaultFoliageRt`, `T_TelperionIdentityLimbPose`), preserving PR #309, PR #310 (`TelperionClearance.ush` + `LiveCount`), and PR #311 (deep-furrow bark Graph `5.4+`) completely intact.

## Acceptance Criteria

1. **Core & FFI Tests:**
   - Unit tests in `telperion-core` verifying: (a) deterministic leaf keys match between `Age N-1` and `Age N` on surviving bearers, (b) `birth_year == age` shoots and chained same-year sub-shoots collapse to the `birth_year < age` ancestor junction, (c) `birth_year < age` wood has exact `[0, 0, 0]` collapse deltas, (d) existing mature builds remain unchanged.
   - FFI + C++ smoke tests verifying `telperion_mesh_foliage_growth` and `telperion_mesh_wood_growth` counts, finiteness, and zero ABI breakage.
2. **Wasm & Guard Budgets:**
   - `cargo test --profile ci -p telperion-core --test generation_limit_guard` and `cargo test --profile ci -p telperion-render --lib compile_size` pass.
   - `npm run build && node scripts/artifact-budgets.mjs` passes with `dist/telperion.wasm <= 1,338,000 B`.
3. **UE 5.9 Material Recook & Zero Regression:**
   - All 4 `.uasset`s recook cleanly with `0` errors / `0` warnings.
   - `scripts/ue-visual-qa.sh` passes `14/14` with `0` material fallbacks.
   - PR #310 collider parity checks (`0` penetrations, `0` snap-backs, `1.000×` blade stretch) and PR #311 deep-furrow bark rendering remain intact.
4. **Quantitative & Visual Continuous Growth Proof (UE 5.9 Live GPU Capture):**
   - Render a Japanese Maple (and Oregon White Oak) growing continuously from `Age 8 -> 14` at `6` frames/year (`36` frames, `SetGrowthProgress` sweeping `0/6..5/6` per year; `0` rebuilds inside each year, 1 `FinalizeGrowthMesh(true)` per integer year).
   - Measure frame-to-frame maple red-leaf pixel coverage delta across all 35 transitions:
     - Every integer-year boundary swap (`Year N-1, u=5/6 -> Year N, u=0/6`) exhibits **zero annual step pop** (ratio of mean boundary-frame `|delta|` to mean intra-year `|delta|` `<= 2.0×`, compared to `~13×` without intra-year expansion).
     - `SetGrowthProgress` executes in `<= 0.15 ms` CPU per call with `0` per-frame allocations.
     - Visually inspect a 1-frame-per-tile contact sheet across 3+ integer-year boundaries confirming smooth acropetal leaf unfurling, smooth shoot elongation from parent buds, smooth interior self-shading fade-out, and zero detached/floating leaves.
   - Verify real-time HWRT Lumen throughput remains `>= 33 FPS` steady-state wall FPS on RTX 3080 at 1080p.
5. **Documentation & Clean Diff:**
   - Update `docs/unreal-plugin.md` documenting `bEnableIntraYearGrowthTransition` and `SetGrowthProgress(float)`.
   - Pass cross-family Flow code review (`SHIP`), pass hosted GitHub Actions CI, and open a clean **Draft PR** with visual contact-sheet proof paths and benchmark numbers.

## Decision Context

- The operator approved the MID contract on 21 December 2026. Keep `SeasonLeafParams.z` and `BarkGrowthFold`. Zero allocations means zero Telperion-owned allocations on progress changes and zero allocations anywhere on unchanged calls. UE 5.9 internally allocates 2 × 56 bytes in `GameThread_UpdateMIParameter` to enqueue the two render-thread updates. Progress must still cause zero mesh or BLAS rebuilds.
- The operator allowed adjusting the timing windows if every six-sample maple year rose monotonically and the boundary ratio stayed below 1.0×. The selected emergence interval starts at 0.08 × stagger and lasts 0.92, with a fourth-root lift after smoothstep. Shedding starts at 0.22 + 0.23 × stagger and lasts 0.55. Both use the original bud motion and end at the original mature state.

## Friction

- Tracing engine allocations took two extra captures (about two minutes). Separate stack tracing from timing. A reusable game-thread counter in the UE harness would need a separate decision because it temporarily replaces the allocator.
- One recook reported 12 cached include warnings (about a minute to inspect). All three files were present. The repeat and the subsequent packaged-material QA both reported zero warnings. Check the commandlet summary in addition to process status. The initial cause remains unknown.
- Two interrupted brush probes cost about two minutes. The full probe was moved to a dedicated local service with a sample-count check. This is a local execution issue.
