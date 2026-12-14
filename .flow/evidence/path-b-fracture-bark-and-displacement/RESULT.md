# Path B fracture bark & silhouette displacement · 14 Dec 2026

## Architecture & storage

Bark synthesis runs as a four-pass `1024×1024` compute graph inside `bark_bake.wgsl` and `material_atlas/bark.rs` (`bake_height` → `bake_curvature` → `bake_surface` → `bake_mip` for mips `1..10`) using two transient `1024×1024` `Rgba16Float` scratch textures per bark bake (dropped immediately after command encoding) and zero static bitmap textures. Resident atlas memory is unchanged from `ce16eb8c4`: 11,184,808 bytes per bark layer and 2,796,200 bytes per leaf layer (leaf atlas untouched).

- **Pass 1 (`bake_height`):** Sheared domain-warped periodic Voronoi fracture plates, flat-topped stepped plateaus, vertical/oblique hoop-tension V-fissures, torn fibrous wood-strand bridges, plate surface crazing, cork micro-flecking, and continuous smooth/papery peeling lip profiles (`loose` regime keeps birch/beech/cherry smooth with zero oak furrows).
- **Pass 2 (`bake_curvature`):** 3×3 Scharr gradient, bilinear directional slope-blur erosion, 3-scale Laplacian curvature (`r = 1, 3, 8`), 8-direction 3-radius horizon cavity AO (`r = 2, 6, 14`), and fresh inner-bark fissure mask.
- **Pass 3 (`bake_surface`):** 3×3 Scharr normal from eroded height + fine fibre gradient, biological roughness (weathered matte outer cork `0.88–0.94`, mature furrow isolation, chalky `~0.95` lichen), and multi-layer pigment/flecking channels.
- **Pass 4 (`bake_mip`):** Periodic 4×4 symmetric tent filter (`[1, 3, 3, 1]/8` per axis, conserving exact areal means across all 11 mips) with Toksvig normal-variance roughness & slope relaxation; mips `9..10` settle normals flat.
- **Runtime shading (`bark.wgsl`, `wood.wgsl`, `forest_wood.wgsl`):** Narrowed cylindrical projection blend (`smoothstep(0.36, 0.64, circle.x²)`), band-limited 2-octave close-range procedural micro-fibre detail (oriented vertically on furrowed bark and horizontally on papery bark, fading cleanly before Nyquist by `2.35 m`), O(1) bounded-cell crustose lichen rosettes on mature convex ridge crests (`roughness ~0.95`, dormant on smooth/young bark), warm ochre/cinnamon inner bark inside deep fresh fissures, geometry-driven damp olive moss on upward-facing mature root flares and shaded lower trunks, rainwater runoff darkening below concave forks/crevices, irregular humic soil splash below `0.35 m`, and clamped analytic peel-lip derivatives (eliminating 1-px dotted lines on Silver Birch).
- **Hero silhouette displacement (`bark.wgsl`, `wood.wgsl`, `forest_wood.wgsl`, `material_atlas.rs`):** Bark bindings (`bark_atlas_a`, `bark_repeat`) are exposed to `VERTEX_FRAGMENT` (leaf bindings remain `FRAGMENT`). `bark_vertex_displacement` pushes mature ridged trunk and root vertices outward (`disp >= 0`) along the geometric normal using the baked macro fracture height field, scaled continuously by `bark_relief(radius, ridge)` and suppressed on papery/smooth bark, clay views, thin twigs (`radius <= ridge`, exact `0.0000 mm`), ultra-near camera clipping (`< 0.24 m`), and far views (`>= 2.35 m`), while preserving `@invariant clip` between depth prepass and lit pass and exact `tests/curve.rs` CPU/GPU tessellation parity.

## Protocol

Matched comparison of `ce16eb8c499ed081e9d4cfbee920f2a02aff5479` (`headless-base`) against this branch (`target/ci/examples/headless`), independent `ci`-profile binaries, seed 7, shipped ages, 1920×1080, 4× MSAA, `--no-figure`. Every native Vulkan/wgpu invocation ran under `flock /tmp/telperion-gpu.lock env VK_LOADER_LAYERS_DISABLE=~implicit~ WGPU_BACKEND=vulkan` on `NVIDIA GeForce RTX 3080` (`NVIDIA 620.85.02`). Three alternating base/candidate pairs per `oregon-white-oak` pose, 8 conditioning frames, 8 warmup, and 120 retained frames per session.

- **Whole:** Default Hero pose (`--view whole`).
- **Close:** `--view whole`, `targetHeight 0.025`, `distance 1.2 m`, `azimuth 135°`, `elevation 9°`, `fov 43°`.
- **Macro:** `--view bare`, `sunAzimuth 150°`, `sunElevation 15°`, `targetHeight 0.027`, `distance 0.39 m` (`0.061` and `0.52 m` for weeping willow stills), `azimuth 135°`, `elevation 1°`, `fov 43°`.

## RTX 3080 timing (budget: ≤ +0.50 ms)

All 18/18 sessions valid. GPU milliseconds, median of 3 session p50s (min–max).

| Pose | Base (`ce16eb8c4`) | Candidate | Delta |
|---|---:|---:|---:|
| Whole total | 1.2879 (1.1881–1.2892) | 1.2017 (1.2001–1.3079) | −0.0862 ms |
| Whole vegetation | 0.5018 (0.4649–0.5018) | 0.4792 (0.4792–0.5192) | −0.0226 ms |
| Close total | 6.0483 (5.7101–6.0718) | 5.8358 (5.8332–6.0321) | −0.2125 ms |
| Close vegetation | 1.0066 (1.0066–1.0168) | 1.1305 (1.1284–1.1336) | +0.1239 ms |
| Macro vegetation | 1.4397 (1.4387–1.4408) | 1.6906 (1.6896–1.6916) | +0.2509 ms |
| Macro surfacing | 4.7739 (4.7724–4.9948) | 4.7744 (4.7744–4.9984) | +0.0005 ms |

Peak median delta across all poses is **+0.2509 ms** (full-screen 4× MSAA macro vegetation), well inside the `+0.50 ms` budget. Steady-state frame timing excludes one-time material atlas baking.

## Visual inspection

Inspected all 12 side-by-side comparison sheets (24 full-resolution 1920×1080 PNGs: `*-{macro,close,whole}-{base,after}.png` + paired `*-{macro,close,whole}.jpg`) in `/tmp/telperion-gallery/path-b-fracture-bark/` across 3 visual iterations for `oregon-white-oak`, `weeping-willow`, `scots-pine`, and `silver-birch`:

- **Oregon White Oak:** Smooth Voronoi pillows replaced by angular fractured cork plates, sub-plate cracking, warm dark fissures, subtle chalky lichen rosettes on convex crests, damp olive moss and humic soil splash on root buttresses, and visibly broken organic trunk silhouettes (`expanded=129 px, receded=0 px` in `bark_displacement.rs`).
- **Weeping Willow:** Deep sheared vertical/oblique fissures with warm inner-bark contrast, rugged craggy silhouette edges on both macro and close-up views, and organic moss/soil grounding across the flared roots.
- **Scots Pine:** Smooth plastic Voronoi polygons replaced by sharp flaky overlapping bark plates, crisp sub-millimetre cork grain, damp root-collar soil transition, and rough organic silhouette edges (even though `depthStrength` and `barkGrainStrength` are `0.0` in the preset).
- **Silver Birch:** Smooth papery white periderm preserved with horizontal striations and lenticels, zero oak furrows, smooth undisplaced cylinder edge, natural root-collar weathering, and complete elimination of the base's 1-pixel dotted Voronoi peel-lip artifacts.
- **Whole trees:** Identical crown silhouettes, exact twig-to-leaf contacts (`0.0000 mm` twig displacement), and zero distance shimmering or brightness shift.

## Checks

- **Rust guards & focused suites:** **127 passed, 0 failed, 7 pre-existing ignored** across `generation_limit_guard` (2), `telperion-render --lib` (`compile_size`, `shader_tests`, `material_atlas`, `bark::live`, `forest::streaming`, `forest::felling`, `forest::curve_arena`: 80), `bark_depth` (1), `bark_detail` (5), `bark_displacement` (1), `bark_distance` (1), `bark_occlusion` (2), `bark_parallax` (1), `bark_plates` (4), `bark_resolution` (3), `bark_score` (1), `bark_structure_colour` (1), `curve` (7), `forest_continuity` (5), `grain` (2), `height_bark` (4), `mature_bark` (3), and `smooth_bark` (2).
  - `bark_resolution`: trunk `mean 3.6584/255, p95 13.25/255, redraw 0/255`; Oak grazing `mean 3.2864/255, p95 11.50/255, redraw 0/255`; Spruce grazing `mean 1.3001/255, p95 3.75/255, redraw 0/255`.
  - `smooth_bark`: European Beech `mean 1.7213/255, p95 4.50/255`; Silver Birch `mean 3.4449/255, p95 10.50/255`.
  - `baked_atlas_is_periodic_across_both_tile_boundaries`: exact integer toroidal wrap in `site()` + periodic linear shears verified `max |h(uv) - h(uv + (1,0))| = 0.000010` and `max |h(uv) - h(uv + (0,1))| = 0.000009`.
  - `bark_displacement` & `bark::live`: close-up Oak `expanded=129 px, receded=0 px`; far distance diff `0 px`; clay room bit-identical; direct GPU compute probe confirms exact `0.0000 mm` on twigs (`r = 8 mm` and `24 mm` even at small `ridge_scale = 0.005`), far distance, clay, and Silver Birch / Yoshino Cherry (at both low and high furrow), `> 2 mm` outward displacement on close mature oak trunk, and nonzero close-range procedural micro-grain on European Beech (`ridge_scale = 0.002`, `barkGrainStrength = 0`).
- **Formatting & JS/Wasm checks:** `cargo fmt --check`, `npm run build`, `node scripts/artifact-budgets.mjs` (`dist/telperion.wasm` 1,069,088 / 1,338,000 ceiling), `npm run typecheck`, `npm test` (**539 passed (539)** across 52 test files), and `npm run render:build` after final shader fixes.
- **Local full gate (`scripts/gate.py --full`):** Intentionally skipped per task brief; full workspace matrix runs in GitHub Actions CI on the Draft PR.
