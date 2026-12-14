---
id: path-b-photoreal-lookdev
title: Photoreal Path B look-dev: neutral AgX + Sky IBL, GTAO + contact shadows + PCSS, natural Studio ground, and analytic micro-fibre bark
after: [path-b-fracture-bark-and-displacement]
---

## Goal

Bring Telperion's Studio and Forest renders from clean procedural CGI to natural daylight photography across close-up bark, roots, crowns, and groves while preserving Telperion's 100% mathematical, zero-bitmap, zero-species-branch architecture (Path B, owner decision 14 Dec 2026). All four look-dev pillars are calibrated together so tone mapping, physical sky IBL, screen-space & shadow-map grounding, Studio floor integration, and analytic micro-fibre bark work as one unified visual system.

## Acceptance Criteria

- **R1 — Neutral Photographic AgX + Shared HDR (`Rgba16Float`) + Full Sky IBL:**
  1. Integrate the shared `Rgba16Float` HDR pipeline, quarter-res glow, multisample-aware per-sample composite, and `64×64×6` physical Sky IBL cubemap (`hdr.rs`, `ibl.rs`, `hdr_post.wgsl`, `sky_ibl.wgsl`) from `origin/feat/shared-hdr-agx-and-sky-ibl` (`f13c0df73`) onto post-PR-#233 `master`.
  2. Replace oversaturated CGI AgX tuning (`AGX_CONTRAST = 1.35`, `AGX_SATURATION = 1.5`) with neutral photographic daylight AgX (`AGX_CONTRAST` in `1.04–1.08`, `AGX_SATURATION` in `1.00–1.05`) and keep `cinema()` subtle and non-oversaturating. Neutral sunlit floors stay neutral within tolerance (`tests/neutral_light.rs`), Clay mode stays byte-identical, and Studio overlays/colliders remain razor-sharp over the toned frame.
  3. Wire `ibl_diffuse(n)` and `ibl_specular(r, roughness)` directly into bark (`bark.wgsl`, `wood.wgsl`, `forest_wood.wgsl`) and foliage (`foliage.wgsl`, `forest_foliage.wgsl`) so upward faces catch cool sky blue, undersides catch warm earth bounce, and waxy leaf cuticles reflect the physical sky gradient.

- **R2 — Half-Res GTAO + Screen-Space Contact Shadows + PCSS Soft Shadows:**
  1. Shared half-res Ground-Truth Ambient Occlusion (GTAO) with depth-aware bilateral filtering (`crates/telperion-render`) darkens tight branch forks, deep canopy interiors, bark crevices, and the contact crease where root buttresses meet the ground. GTAO multiplies strictly indirect/IBL ambient light, never direct sunlight.
  2. Short 6–8 step screen-space depth raymarch along `u.sun_direction` at close/mid range casts sharp micro-shadows from millimetre bark plates, twigs, and root flares where shadow maps lack resolution, multiplying strictly direct sunlight.
  3. Contact-hardening soft shadows (PCSS: blocker search + distance-scaled rotated Vogel-disk PCF penumbra) in Studio (`common.wgsl`) and Forest near cascade (`forest_wood.wgsl`, `forest_foliage.wgsl`, `forest_terrain.wgsl`, `forest_undergrowth.wgsl`) keep shadows crisp at root/trunk contact and soften them smoothly with blocker distance. All three terms are dormant in Clay mode and `View::Leaf`, and deterministic frame-to-frame.

- **R3 — Natural Studio Ground Integration:**
  1. Concentric Studio ground geometry (`scene/room.rs`) and fragment shading (`scene.wgsl`) add subtle procedural root-collar soil mounding around the trunk base (`r < ~3–4 m`) transitioning into band-limited mottled meadow/forest-floor micro-detail (grass blades, soil grains, duff, micro-normal breakup, roughness variation, and grazing IBL specular).
  2. Procedural fallen leaf/needle/twig litter ring scattered mathematically around the root flare and drip line, tinted continuously from the tree's own leaf/dead-leaf/bark palette with zero species branches, dormant when bare (`crown_radii.w < 0.5`), tiny, or `groundVariation == 0`.
  3. Soft natural atmospheric horizon and aerial perspective blending the far floor smoothly into the sky without a hard CGI horizon line, while keeping Clay mode clean/neutral, `groundVariation == 0` exact flat, and `hazeDistance == 0` un-hazed (`tests/environment.rs`, `tests/neutral_light.rs`).

- **R4 — Analytic Pixel-Sharp Close-Up Bark Micro-Fibre, Grazing Rim Sheen & Non-Stationary Living Imperfection:**
  1. Band-limited, derivative-clamped (`fwidth`) pixel-frequency micro-detail cascade in `bark.wgsl` delivers sub-millimetre fibrous wood micro-normals and microscopic roughness contrast (chalky `~0.96` lichen vs `~0.88` dusty outer cork vs `~0.55` damp/resinous crevices) without bilinear softness or distance aliasing (`tests/bark_resolution.rs`, `tests/smooth_bark.rs`).
  2. Subtle Charlie/Ashikhmin grazing micro-fibre velvet rim sheen lobe on rough bark and mossy root tops (`bark_light` in `bark.wgsl`), catching grazing sunlight and skylight along trunk contours without a synthetic Fresnel outline.
  3. Non-stationary macro breakup: smooth C-infinity anatomical bark-flow UV swirl around healed knots and branch-collar whorls (`bark_coords_collar`), concave `socket_contact` collar runoff & darkening, directional sun-bleached vs shaded damp moss asymmetry with vertical tannin/rain streaks below forks, and ~3–5% deterministic natural aging/sun-stress/bronzing variation in healthy crowns (`foliage.wgsl`, `forest_foliage.wgsl`, dormant on flowers, withered/full-autumn leaves, and zero-variation tests).

- **R5 — RTX 3080 Verification, Visual Iteration & Performance Budget:**
  1. Capture matched base (`b4c04a43a`, post-PR #233 `master`) vs. after 1920×1080 4× MSAA stills on RTX 3080 (`flock /tmp/telperion-gpu.lock env VK_LOADER_LAYERS_DISABLE=~implicit~ WGPU_BACKEND=vulkan`) into `/tmp/telperion-gallery/path-b-photoreal-lookdev/` for `oregon-white-oak` (`macro`, `close`, `whole`, `clay`), `scots-pine` (`macro`, `close`, `whole`), `japanese-maple` (`close`, `whole`), `yoshino-cherry` (`close`, `whole`), `weeping-willow` (`macro`, `close`), `silver-birch` (`macro`, `close`), plus 8-tree grove (`grove-establishing`) and live Chromium WebGPU Studio + Landscape proofs (`studio-lit.png`, `landscape-live.png`). Inspect every rendered image directly and iterate visually until the combined look reads as natural daylight photography.
  2. Total RTX 3080 Studio vegetation p50 delta stays within `<= +1.20 ms` across all four pillars combined, keeping 1080p Studio well under ~4–5 ms and 256-tree Landscape locked at 60 FPS.
  3. Focused Rust render/shader/guard tests (`generation_limit_guard`, `compile_size`, `telperion-render` suite), `npm run build` + `artifact-budgets.mjs` + `npm run typecheck` + `npm test`, live locked WebGPU browser proof, cross-family review on Main Codex (`gpt-6.3-astra`) to `SHIP`, and GitHub Actions CI green on an unmerged Draft PR.

## Boundaries

- Zero static/scanned bitmap textures anywhere; zero species or template branches in generator or renderer.
- No changes to `crates/telperion-core/` presets, growth rules, or geometry contracts; no changes to the leaf/bark bake atlas byte budgets or public JS/Wasm APIs.
- Do not merge the Draft PR; do not touch `gno-serve.service`.

## Decision Context

- **Depth-prepass + half-res compute occlusion (`ssao.rs` + `ssao.wgsl`) before lit passes:** Splitting the existing `depth_only` prepass (plus a 1,344-triangle concentric floor depth draw in Studio, and terrain/wood depth in Forest) ahead of the lit pass lets a shared half-resolution compute module compute GTAO (Jimenez 2016 horizon integration + depth-aware separable bilateral filter) and 8-step full-res-depth screen-space sun contact shadows into a single half-res `Rgba16Float` texture (`r = gtao`, `g = contact_sun`, `b = linear_z`, `a = 1.0`). Lit shaders perform a 4-tap depth-aware bilateral upsample (`screen_occlusion`) to multiply GTAO strictly onto indirect/IBL ambient light and contact shadows strictly onto direct sunlight—without a multi-render-target G-buffer, at ~14 MiB VRAM at 1080p and well inside the `+1.20 ms` frame budget. When dormant (Clay, `View::Leaf`, reflection mirror), a 1×1 white `(1, 1, 0, 0)` texture is bound with zero shader branches.
- **PCSS via `textureLoad` blocker search + Vogel-disk PCF:** Reading `shadow_map` / `near_shadow_map` directly with `textureLoad` requires zero extra sampler bindings or bind-group layout changes. A 12-tap blocker search with full-lit early-out followed by a 12-tap Vogel-disk hardware comparison PCF (unrotated in Studio for exact half-resolution agreement; deterministic IGN-rotated in Forest near cascade) replaces the fixed 25-tap square PCF kernel, sharpening root/ground contact while softening high-canopy shadows at equal or lower GPU cost (and falling back cleanly to 3×3 box PCF when `shadow_filter.z == 0`).
- **Zero-uniform Studio ground integration:** Using existing `u.ground_dry.w` (`groundVariation`), `u.crown_radii` (`xyz` radii, `w = 1` when a live crown stands on stage), `u.leaf_front`, `u.leaf_dead`, `u.bark`, and `u.leaf_detail` drives root-collar soil mounding, micro-meadow relief, and the fallen litter ring continuously with zero uniform layout changes and exact dormancy when `groundVariation == 0` or `is_clay()`.
- **Evidence:** Matched RTX 3080 timings, pixel diffs, live WebGPU proofs, and side-by-side JPEG sheets will be recorded in [RESULT.md](../evidence/path-b-photoreal-lookdev/RESULT.md).

## Digest

No `[inferred]` requirements. Unifies four Path B photorealism pillars on post-PR-#233 `master`: (R1) shared `Rgba16Float` HDR, neutral photographic AgX, and physical `64×64×6` Sky IBL wired into bark and leaves; (R2) half-res GTAO (indirect only), screen-space sun contact shadows (direct only), and PCSS contact-hardening shadows; (R3) organic Studio root-mound/meadow/litter/horizon ground integration; and (R4) pixel-frequency analytic bark micro-fibre, Charlie grazing rim sheen, branch-collar UV swirl, directional weathering, and natural 3–5% crown variation. Held to zero bitmaps, zero species branches, byte-identical Clay, `<= +1.20 ms` RTX 3080 Studio p50 delta, full visual inspection across 6 species + grove + live Studio/Landscape WebGPU, cross-family review to `SHIP`, and green CI on an unmerged Draft PR.
