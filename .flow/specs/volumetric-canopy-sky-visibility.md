---
id: volumetric-canopy-sky-visibility
title: Volumetric 3D canopy sky-visibility, sun-shade leaf allometry, and Studio 4-preset lighting rigs
after: [path-b-photoreal-lookdev]
---

## Goal

Replace Telperion's coarse single-ellipsoid crown self-shadowing (`through_crown` / `depth_in_crown`) with real 3D volumetric `sky_visibility` computed from the generator's Beer-Lambert `LightField`, couple individual leaf/spray allometry gently to local sky exposure while conserving crown optical leaf area, and expose a calm 4-preset physical lighting rig switcher (`Daylight` / `Overcast` / `Backlight` / `Low sun`) in Tree Studio. All materials remain 100% mathematical and procedural (Path B, zero static/scanned bitmap textures, zero species branches).

## Acceptance Criteria

- **R1 — Real 3D Volumetric `sky_visibility` in `telperion-core` (Leaves + Wood):**
  1. At mature conversion time (`convert.rs`), build a conversion-time volumetric `LightField` incorporating realized sagged crown foliage deposits (scaled by seasonal leaf retention/expansion), neighbor `ExternalCanopy`s, and environmental `Occluder`s, extending down to ground (`z = 0`) so sheltered lower boughs and trunks under dense crowns receive accurate overhead attenuation. Annual growth sweeps remain unchanged. Evaluate 9-ray vs 13-ray sky hemisphere sampling and record the measured fidelity/cost tradeoff in `## Decision Context`.
  2. Export per-leaf-instance `sky_visibility: Vec<u8>` (`0` = deep sheltered interior, `255` = open sky) on `foliage::Instances` in lockstep with `leaves` across prefix ordering, truncation, clumping, merging, and culling, leaving the 12-byte `packed::Leaf` layout untouched. Organs/flowers (`place_blooms` / `place_blooms_in`) and rosette/non-carried leaves carry coherent `sky_visibility`.
  3. Export per-point `sky_visibility: f32` on wood `CurvePoint` (packed into the existing 32-byte `PackedPoint` keeping full 23-bit octahedral frame precision and storing 5-bit `sky_visibility` across word 7 bits `28..31` + word 3 bit `31`, keeping `POINT_WORDS = 8` and preserving bit-accurate nearly-vertical rings) and per-vertex `sky_visibility: Vec<u8>` on `SurfaceChunk` (`SurfaceMesh`) and `Tessellation`.
  4. Zero species branches; works continuously across all 12 shipped presets and responds automatically to environmental `Occluder`s and forest neighbors.
  5. Deterministic unit tests verify: (a) interior crown leaves have strictly lower mean `sky_visibility` than outer upper-shell leaves on mature broadleaf and conifer presets; (b) sheltered interior boughs under the crown have strictly lower `sky_visibility` than exposed outer/upper tips; (c) placing an overhead `Occluder` measurably reduces `sky_visibility` beneath it.

- **R2 — Optical-Area-Conserving Sun-vs-Shade Leaf Allometry:**
  1. In `crates/telperion-core/src/pipeline/grow/foliage_pack.rs`, modulate individual leaf/spray scale gently by local `sky_visibility` (tighter sun-leaves on exposed outer/upper tips, broader shade-leaves in sheltered interior, `~0.90x–1.10x`, clamped `0.88x–1.12x`), normalized crown-wide by area-weighted quadratic mean so total modeled optical leaf area stays conserved within `< 2%` of baseline and remains invariant to `Detail::foliage_prefix`.
  2. Zero species branches; deterministic unit test verifies exposed outer leaves have strictly smaller mean scale than sheltered interior leaves while total modeled optical leaf area stays conserved within `< 2%`.

- **R3 — True Volumetric Canopy Depth in `telperion-render` (Studio + Forest):**
  1. Upload and sample per-instance foliage `sky_visibility` (packed 4 `u8`s per `u32` storage buffer in Studio `foliage.rs`/`select` and Forest `FoliageArena`/`DetailFoliagePage`, plus area-weighted cluster `sky_vis` on `ClusterNodeGpu` interpolated across parent-child splits) and per-vertex wood `sky_visibility` (packed into existing free high bits of Studio word 9 and Forest word 10 with zero vertex size increase) across `foliage.wgsl`, `forest_foliage.wgsl`, `bark.wgsl`, `wood.wgsl`, `forest_wood.wgsl`, `curve_walk.wgsl`, `curve_emit.wgsl`, `forest_curve.wgsl`, and wire serialization (`forest/wire.rs` `TMW1 v5`, `forest/wire/packed.rs` `TPK1 v3`).
  2. Replace/refine the coarse single-ellipsoid `through_crown` / `depth_in_crown` terms on volumetric trees with true volumetric `sky_visibility` while keeping synthetic meshes without `sky_visibility` (such as unit test shells) backward-compatible and `crownShade == 0` / `skyOcclusionStrength == 0` / `View::Bare` / Clay mode dormant. Calibrate against the neutral photographic AgX + Sky IBL + GTAO baseline so dark interior pockets stay richly detailed and natural (never crushed black or neon CGI).
  3. Keep GPU performance within `<= +0.15 ms` RTX 3080 p50 delta across Studio & Forest views; preserve `telperion-core --no-default-features`, Wasm bindings, and `scripts/artifact-budgets.mjs` ceilings.

- **R4 — Studio 4-Preset Lighting Rig Switcher (`Daylight` / `Overcast` / `Backlight` / `Low sun`):**
  1. Add a clean, calm, compact 4-preset lighting-rig switcher in Tree Studio (`apps/studio/`) accessible directly on stage and synchronized with the `Scene -> Lighting` panel, adjusting calibrated physical sun direction, sun-to-sky ratio, sky zenith/horizon tint, and solar glow without mutating tree parameters: `Daylight` (default), `Overcast`, `Backlight`, `Low sun`.
  2. Verify desktop (`1280×900`) and mobile (`390×844`) legibility, calm hierarchy, zero console errors, and zero overflow/clutter.

- **R5 — Proof, Visual Inspection, Review & CI:**
  1. Capture before-vs-after RTX 3080 native Vulkan stills (serialized via `flock /tmp/telperion-gpu.lock env VK_LOADER_LAYERS_DISABLE=~implicit~ WGPU_BACKEND=vulkan`) into `/tmp/telperion-gallery/volumetric-canopy-sky-visibility/` (`*-base.png`, `*-after.png`, plus compact paired `.jpg` sheets in `.flow/evidence/volumetric-canopy-sky-visibility/`) covering Oregon White Oak, Japanese Maple, Norway Spruce, Weeping Willow, an Alcove/Obstacle tree, and the 8-tree Forest Grove across `Daylight`, `Overcast`, `Backlight`, and `Low sun` (plus Studio UI desktop/mobile screenshots).
  2. Visually inspect every captured PNG via `read_file` before review and record honest findings and `generation_digest` lines (the repository's live deterministic digest tool replacing `space_hash`) in `.flow/evidence/volumetric-canopy-sky-visibility/RESULT.md`.
  3. Pass all verification gates (`generation_limit_guard`, `compile_size`, `telperion-core` default and `--no-default-features`, `telperion-render`, `telperion-wasm`, `npm run build`, `node scripts/artifact-budgets.mjs`, `npm run typecheck`, `npm test`) and cross-family review on Main Codex (`gpt-6.3-astra`) to `SHIP` with 0 open findings, then open an unmerged Draft PR.

## Boundaries

- No static/scanned bitmap textures (Path B mathematical/procedural only).
- No species-specific branches (`if oak ... else if birch ...`).
- Do not change the 12-byte `packed::Leaf` layout (`WORDS = 3`).
- Do not change annual growth `LightField` sweeps inside `GrowthSession::step_year`.
- Do not merge the PR; open as an unmerged Draft PR for operator visual inspection.

## Decision Context

- **Base branch:** Branched off `feat/path-b-photoreal-lookdev` and rebased cleanly onto `origin/master` (`b47bbc0a9a54f33c182f190c27fb754a489826ae`, squash-merge of PR #234 Neutral AgX + Sky IBL + GTAO baseline) once PR #234 landed.
- **Zero-bloat wood & curve packing:** `PackedPoint` stays 32 bytes (`POINT_WORDS = 8`) while keeping full 23-bit octahedral frame components (preserving nearly-vertical ring parity at `2 * f32::EPSILON`) and storing 5-bit `sky_visibility` (`0..=31`, step `1/31`) across the 4 spare bits in word 7 (`28..31`) plus bit 31 of non-negative `radius` in word 3. Studio `CurveGpu` ring records use existing unused word 23 and pack `sky_visibility` into bits `24..31` of vertex word 9 (`VERTEX_FLOATS = 10` unchanged); Forest `ForestCurveArena` and `WoodArena` pack `sky_visibility` into bits `16..23` of vertex word 10 (`FOREST_WOOD_VERTEX_FLOATS = 11` unchanged, below bit 31 `FELL_HINGED` and above low 16-bit `local_limb`).
- **9-ray vs 13-ray sky hemisphere benchmark (measured in `sky_visibility_tests::benchmark_9_ray_vs_13_ray_sky_visibility`):**
  - `oregon-white-oak` (8,820 voxels): 9-ray `0.55 ms`, 13-ray `0.76 ms` (`+0.21 ms`), RMS diff `0.0175`, max diff `0.0793`.
  - `japanese-maple` (2,805 voxels): 9-ray `0.26 ms`, 13-ray `0.35 ms` (`+0.09 ms`), RMS diff `0.0120`, max diff `0.0720`.
  - `norway-spruce` (10,400 voxels): 9-ray `0.68 ms`, 13-ray `0.94 ms` (`+0.26 ms`), RMS diff `0.0123`, max diff `0.0706`.
  - **Choice:** Use 13-ray CIE overcast sky hemisphere (`1` zenith + `6` at `58°` + `6` staggered at `24°`) for mature conversion-time `sky_visibility` (`< 1 ms` across all tested mature species, noticeably smoother azimuthal sampling than 9-ray, while leaving annual growth's 9-ray sweep bit-identical).
