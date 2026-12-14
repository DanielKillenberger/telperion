# Shared bark measurements · 14 Dec 2026

## Storage and filtering

A pair holds two RGBA8 arrays, each with a full mip chain. Their combined layer payload is 8 × (4 × edge² − 1) / 3 bytes. The bark pair goes from 2,796,200 bytes to 11,184,808. The leaf pair stays at 2,796,200. These are resident texture payloads, excluding driver alignment and transient reallocations.

| Allocation | Base bytes | New bytes | Change |
|---|---:|---:|---:|
| Studio, one layer each | 5,592,400 | 13,981,008 | +8 MiB |
| Forest, four each | 22,369,600 | 55,924,032 | +32 MiB |

The [previous 1,024-tree measurement](../photoreal-bark-and-materials/SUMMARY.md) reports four live layers each. The new mixed forest storage test exercises 1,024 assignments with four distinct inputs on the real GPU atlas. The streaming test checks reuse, growth and clear. No new full-forest capture. Each additional allocated bark layer costs another 8 MiB over base, including spare capacity.

The pinned wgpu-core at 165ebd16 clamps anisotropy to one without ANISOTROPIC_FILTERING. Bark uses all linear filters. Leaf sampling and baking retain their original settings.

## Protocol

Compare a53cd4e34 with this branch using independent ci-profile headless binaries, seed 7, shipped ages, 1920×1080, four samples, no figure. Every GPU invocation runs through `flock /tmp/telperion-gpu.lock env VK_LOADER_LAYERS_DISABLE=~implicit~ WGPU_BACKEND=vulkan`. RTX 3080, NVIDIA 620.85.02. The timing measurement runs Studio's native Renderer with GPU timestamp queries. Three alternating base/candidate pairs per Oregon white oak pose, 8 conditioning frames, 8 warmup and 120 retained per session.

- Whole uses the default Hero pose.
- Close aims at 0.025 of tree height, distance 1.2 m, azimuth 135°, elevation 9°, field of view 43°.
- Macro uses bare wood with sun azimuth 150°, elevation 15°. Aim at 0.027 height and 0.39 m, or 0.061 and 0.52 m for willow to clear its roots. Camera angles 135°, 1° and 43°. Distance is to the trunk axis, so the gap to the irregular bark is approximate.

## Timing

All 18 sessions valid. GPU ms, median of session medians and range. Frame total includes selection, cached shadow, surfacing and vegetation. The bare macro omits selection, so the harness reports vegetation and surfacing separately.

| Pose | Base | Candidate | Delta |
|---|---:|---:|---:|
| Close total | 5.7667 (5.7595–5.7672) | 5.7462 (5.7436–5.7464) | −0.0205 |
| Whole total | 1.1937 (1.1889–1.1945) | 1.1981 (1.1855–1.2905) | +0.0044 |
| Close vegetation | 1.0332 (1.0322–1.0332) | 1.0127 (1.0107–1.0138) | −0.0205 |
| Whole vegetation | 0.4649 (0.4628–0.4659) | 0.4690 (0.4618–0.5018) | +0.0041 |
| Macro vegetation | 1.4316 (1.4305–1.4316) | 1.4377 (1.4367–1.4377) | +0.0061 |
| Macro surfacing | 4.7724 (4.7721–4.7726) | 4.7724 (4.7721–4.7724) | 0 |

The largest median increase was 0.0061 ms. The distant branch returns before the intersection and horizon queries. The timing comparison covers steady draws, excluding one-time material generation.

## Inspection

Inspected all 24 PNGs as matched sheets and checked native-resolution macro crops. Local gallery `/tmp/telperion-gallery/shared-pbr-bark/` has oregon-white-oak, silver-birch, scots-pine and weeping-willow JPEGs plus -macro, -close and -whole full-size pairs. Each sheet reads base left, change right.

Oak has fine vertical fibres across the large pale plates. Birch keeps the transverse marks and gains pale peel outlines. Small dotted lines visible at extreme zoom also occur in the base. Pine breaks up the smooth orange-brown plates with narrower fissures. Willow shows stronger grain and torn crowns on the scales. Whole-tree silhouettes and canopy appearance hold. These comparisons show improvement, with room for further work on the regular plate shapes. They cannot establish photographic realism or exclude all motion artefacts.

## Checks

67 passed, 5 pre-existing ignored across compile_size, shader_tests, material_atlas, forest::streaming, generation_limit_guard, bark_depth, bark_detail, bark_distance, bark_occlusion, bark_parallax, bark_plates, bark_resolution, bark_structure_colour, grain, height_bark, mature_bark and smooth_bark. Oak trunk 2× reduction mean 3.5387 and p95 12.75. Grazing oak mean 2.8568 and p95 8.75. Redraw error zero. Earlier candidates reduced trunk-to-branch contrast, leaked grain scale into a dormant channel and aliased at half resolution. Kept all thresholds and adjusted radial depth, split pigment and filtering.

Cargo formatting, npm build, artifact ceilings, typecheck and 539 tests passed. Shader-only refinements added filtered fibrils and centred the trace. Rechecked formatting, Rust, shader and native render tests and rebuilt the browser renderer for that change.

Live check under the same lock with RENDER_HEADLESS=1 and npm run test:render passed in headless Chromium on NVIDIA Ampere. All 12 presets, age dial, whole/bare/leaf, two timed views, two orbits, software refusal. No optional soak. The native paired timings above isolate the 1080p renderer.

## Grazing review

The initial march stretched detail across the willow silhouette and the oak's left edge. The step count now follows distance and profile depth alone. Shorten the ray as the surface turns away, and centre its height range on the mesh. This reduced horizontal streaks on the same two 1080p crops. At extreme grazing angles the underlying surface still foreshortens. The live probe can sample a finer stride than the production four to six intervals without silently clamping its input.

The historical 512² figures in continuous-tree-space-fidelity and the ten-mip comment in the out-of-scope common.wgsl describe only the leaf allocation now.
