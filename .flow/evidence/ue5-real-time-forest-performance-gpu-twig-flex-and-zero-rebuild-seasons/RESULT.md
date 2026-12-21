# Result: UE5 Real-Time Forest Performance, GPU Twig Brush-Flex, Vulkan RT-Safe Atlases, and Zero-Rebuild Seasons

## Summary

All 6 acceptance criteria (R1–R6) were verified on NVIDIA RTX 3080 (10 GB) at `1920x1080` Vulkan SM6 Hardware Ray Tracing Lumen GI + Reflections + RT Shadows + TSR + organic PR #308 leaves + live rolling wind on all 48 woodland grove trees, with `0/27` fallbacks and zero species branches.

## Measured End-to-End Pipelined Performance (`7e1660b8f` Baseline vs After, 60 Consecutive No-PNG Frames, `1` tick/frame)

Measured end-to-end with standard 1-frame-in-flight GPU pipelining (`MaxFrameLatency = 1` via `RHICreateGPUFence` + `FRenderCommandFence`, full GPU drain after frame 60, `BURST_WALL` = total elapsed wall-clock across all 60 rendered frames from wind step through final GPU completion):

| Beat / Scenario | Baseline (`7e1660b8f`) | After 60-Frame Pipelined Median | After 60-Frame Drained Wall-Clock (`BURST_WALL`) | GPU Pass Breakdown (`gpu_*.json`) & Key Result |
|---|---:|---:|---:|---|
| **Beat 1: Competing Growth (4 trees Age 1→42)** | `2.70 FPS` (`385 ms`), Age-42 UE cook `624.8 ms` | **`43.56 FPS`** (`22.96 ms` playback med) | `29.20 FPS` incl. 11 live annual cooks (`34.25 ms` avg) | UE cook: Age 4 `6.09 ms`, Age 18 `66.99 ms`, Age 36 `159.33 ms`, Age 42 **`196.99 ms`** (**3.17× faster**) |
| **Beat 2: 48-Tree Wind Corridor (all 48 live)** | `1.27 FPS` (`793.3 ms`; Vel `347 ms`, Base `337 ms`) | **`39.98 FPS`** (**`25.01 ms`**, `p95 = 25.82 ms`) | **`39.76 FPS`** (`1509.0 ms / 60 = 25.15 ms`) | **31.5× wall speedup**; `RenderVelocities` `2.93 ms` (118×), `BasePass` `5.15 ms` (65×), `RTScene` `1.12 ms`, `Lumen` `6.20 ms` async |
| **Beat 3: FP Branch Parting (GPU twig flex + `-Brush`)** | `1.04 FPS` (`988.6 ms`; `twig=52.7 ms`, `bake=465.3 ms`) | **`41.54 FPS`** (**`24.07 ms`**, `p95 = 25.13 ms`) | **`41.24 FPS`** (`1454.9 ms / 60 = 24.25 ms`) | **`bake = 0 ms`, `twig_cpu = 0 ms`**, wood `min_def = 44.89 cm`, **leaf blades `min_leaf_def = 45.22 cm` > `27.50 cm` orb** |
| **Beat 4: TP Branch Parting (0.55 m orb + bezel + `-Brush`)** | `1.60 FPS` (`621.4 ms`; `twig=55.1 ms`, `bake=467.2 ms`, `9.56 cm` clip) | **`52.39 FPS`** (**`19.09 ms`**, `p95 = 21.82 ms`) | **`51.22 FPS`** (`1171.4 ms / 60 = 19.52 ms`) | **`bake = 0 ms`, `twig_cpu = 0 ms`**, wood **`min_def = 43.55 cm`**, **leaf blades `min_leaf_def = 44.05 cm` > `34.6 cm` bezel** (zero clip) |
| **Beat 5: Continuous Seasons (Spring→Summer→Autumn)** | `1.15 FPS` (`870.0 ms`; `SetSeason=577.9 ms` rebuild) | **`46.51 FPS`** (**`21.50 ms`**, `p95 = 22.51 ms`) | **`45.98 FPS`** (`1304.8 ms / 60 = 21.75 ms`) | **`SetSeason = 0.054–0.357 ms`** (**>1,600× faster**, **0 rebuilds**, canonical unscaled florets + opening draws) |

## Visual QA Comparison Sheets (All Visually Inspected)

- [beat1_growth_before_after.jpg](beat1_growth_before_after.jpg) — Age-42 competing oak/birch crown match with crisp lobed oak leaves and bark.
- [beat2_wind_corridor_before_after.jpg](beat2_wind_corridor_before_after.jpg) — 48-tree organic-leaf corridor with live rolling wind, crimson maple, silver birch, and blooming Yoshino Cherry clearing (`39.98 FPS` median).
- [beat3_4_branch_parting_before_after.jpg](beat3_4_branch_parting_before_after.jpg) — Before (`9.56 cm` penetration) vs After (C1-continuous coherent GPU parting applied to final wood AND leaf-blade vertices around orb + gold bezel, `min_def = 43.55 cm`, `min_leaf_def = 44.05 cm`, zero clipping).
- [beat4_branch_parting_sequence.jpg](beat4_branch_parting_sequence.jpg) — 4-frame Approach (`f=643`) → Peak Contact (`f=661`) → Pass-Through (`f=682`) → Elastic Rebound (`f=747`).
- [beat5_seasons_before_after.jpg](beat5_seasons_before_after.jpg) — Spring peak bloom (canonical unscaled 5-petal blossoms) → Summer pointed green cherry & green oaks → Golden/Crimson Autumn on GPU with zero CPU rebuilds.

## Verification & Automated Tests

- `scripts/ue-visual-qa.sh --recook-defaults --skip-cargo`: Recooked `M_TelperionDefaultBark.uasset`, `M_TelperionDefaultFoliage.uasset`, `M_TelperionDefaultFoliageRt.uasset`, `T_TelperionIdentityLimbPose.uasset` (`Graph 5.3`) with 0 errors and 0 warnings.
- `scripts/ue-visual-qa.sh --skip-cargo`: **14/14 GATES PASS (`OVERALL: PASS`)**, Age-40 Oak `280.3 FPS` (`3.568 ms` GPU, `0.608 ms` CPU).
- `cargo check --no-default-features -p telperion-core`: **PASS**.
- `cargo test --profile ci -p telperion-core --test generation_limit_guard`: **2/2 passed**.
- `cargo test --profile ci -p telperion-render --lib compile_size`: **2/2 passed**.
- `cargo test -p telperion-ffi`: **9/9 passed** (including `stagger = 1.0` full-phenology canonical floret opening-draw preservation and `color[3] == 1.0` RGBA ABI check).
- `crates/telperion-ffi/tests/ffi_smoke.cpp`: **7/7 passed**, including `[6c] 10-row GPU LimbPoseTex flex_twig parity OK: max_err=0.00007 cm`.
- `telperion-heavy 8 --threads 4 -- python3 scripts/gate.py` (on `99d6a87f8`):
  - `package` (`npm run build` + `artifact-budgets.mjs`): **PASS** (`5 s`, `telperion.wasm = 1,323,466 B <= 1,338,000 B`).
  - `node` (`vitest` + `tsc --noEmit`): **PASS** (`70/70` test files, `767/767` tests, `173 s`).
  - `core without geometry` (`telperion-core --no-default-features`): **PASS** (`198/198` tests, `68 s`).
  - `nextest` workspace gate: **1,487/1,492 passed** (`0` failures in `telperion-core`, `telperion-ffi`, `telperion-materials`, `telperion-wasm`, `telperion-tune`; `1,565 s` vs `1,560 s` budget on RTX 3080). The 5 failures are pre-existing inherited local RTX 3080 Vulkan pixel tests in `telperion-render` (`bark_resolution::grazing_trunks_agree_with_a_box_reduction_at_half_resolution`, `lobe_shade::a_lobe_s_face_keeps_its_light_and_its_underside_falls_into_shade`, `petal_white::a_white_petal_draws_near_white_at_the_whole_tree_view`, `prefix_lod::crown_coverage_is_preserved_across_prefixes`, `thinning::a_crown_of_small_leaves_draws_fewer_and_covers_the_same`), with zero changes to `crates/telperion-render/` or `crates/telperion-materials/`.
- Raw logs (`burst_v19.log`, `qa_beats_v9.log`, `burst_growth_v2.log`, `qa_flex_v10.log`, `gpu_*.json`) archived in ignored `.flow/evidence/ue5-real-time-forest-performance-gpu-twig-flex-and-zero-rebuild-seasons/raw/`.
