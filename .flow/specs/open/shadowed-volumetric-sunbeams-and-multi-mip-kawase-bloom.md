---
id: shadowed-volumetric-sunbeams-and-multi-mip-kawase-bloom
title: Shadowed Volumetric Sunbeams and Multi-Mip Kawase Bloom
---

## Goal

Bring two high-impact lighting and atmosphere techniques from NVIDIA's `vk_forest_ray_tracing` pipeline natively into Telperion's shared WebGPU renderer (`crates/telperion-render`), upgrading both Tree Studio (the 500-tree demo) and the Forest/Landscape valley without requiring hardware ray tracing or external textures:

1. **Shadowed volumetric sunbeams and height fog** (adapted from NVIDIA's `fog_raymarch.comp.glsl` / `fog_common.h` / `fog_apply.comp.glsl`): a quarter-resolution ("veil") compute pass marching along camera rays against the existing scene depth buffer and sun shadow maps (`shadow_map`, plus `near_shadow_map` in `ForestRenderer`), with interleaved gradient noise jitter, exponential height fog + subtle 3D fBm drift, and Henyey-Greenstein forward scattering, followed by a depth-aware bilateral upsample composited into the HDR buffer before bloom and AgX tonemapping.
2. **Multi-mip Dual-Kawase atmospheric bloom** (adapted from NVIDIA's `compositing.comp.glsl`): replace the single quarter-res 9-tap Gaussian pass in `crates/telperion-render/src/hdr.rs` and `crates/telperion-render/src/shaders/hdr_post.wgsl` with a firefly-safe 4-mip Dual-Kawase downsample + additive tent-filter upsample pyramid so backlit translucent foliage, sun rims, sunbeams, and the glowing Two Trees (Telperion & Laurelin) carry wide, cinematic halation.

## Acceptance Criteria

- **AC1 — Dormant-at-zero continuous parameters (`SceneRow`):** Add three continuous numeric parameters to `crates/telperion-render/src/scene/row.rs` (wired through `Uniforms` in `scene/frame.rs` and `shaders/common.wgsl`, plus Studio wire/TS types):
  - `volumetricFog` (`0.0..=1.0`, default `0.0`): overall scattering density / strength. Strictly dormant at `0.0` (skips the volumetric ray-march dispatch completely so existing neutral-daylight test baselines and GPU timing stay unchanged).
  - `volumetricHeight` (`0.5..=200.0`, default `16.0` m): exponential height-fog falloff scale above ground.
  - `volumetricAnisotropy` (`0.0..=0.95`, default `0.72`): Henyey-Greenstein forward-scattering anisotropy `g`.
- **AC2 — Quarter-res shadowed volumetric ray march & depth-aware bilateral composite:**
  - Works identically across both single-tree `Renderer` (`crates/telperion-render/src/lib.rs`, MSAA and single-sample) and `ForestRenderer` (`crates/telperion-render/src/forest/passes/`), sampling the active sun shadow map(s) per march step (16–24 jittered steps with single-pixel depth fetch to avoid silhouette interpolation bleeding).
  - Composites via depth-aware bilateral upsampling into the linear `Rgba16Float` HDR picture prior to bloom and AgX tonemapping. Never runs in `View::Clay`, `View::Leaf`, or planar water reflection mirror passes.
  - Produces crisp, unmistakable crepuscular sunbeams piercing through individual branches and leaves under Backlight and Low sun poses, with zero halo bleeding across sky/canopy silhouettes and zero flicker on static frames.
- **AC3 — Multi-mip Dual-Kawase bloom pyramid (`hdr.rs`, `hdr_post.wgsl`):**
  - Upgrades `Hdr` bloom from 1-level quarter-res Gaussian to a 4-mip Dual-Kawase downsample + tent-upsample pyramid with Karis-weighted bright-pass extraction so single hot pixels do not pulse or flicker.
  - Preserves exact pass-through in `View::Clay` and `Grade { exact: true }` modes, and keeps neutral Daylight bloom subtle and grounded while making Backlight, Low sun, and Two Trees emission visibly richer.
- **AC4 — Studio & Landscape lighting rig integration:**
  - Expose `volumetricFog`, `volumetricHeight`, and `volumetricAnisotropy` in `apps/studio/Lighting.tsx` (using parameter terminology, never "dials") and enable tasteful default volumetric sunbeams on the **Backlight** and **Low sun** Studio lighting rigs (keeping **Daylight** and **Overcast** at `0.0`).
  - Enable matching volumetric sunbeams on **Golden Hour** and **Morning Mist** moods in `apps/landscape` (keeping **Clear Noon** at `0.0`).
- **AC5 — Performance, Wasm budget, and visual proof:**
  - Dormant overhead (`volumetricFog = 0.0`): within measurement noise of baseline on `Renderer` and `ForestRenderer`.
  - Active overhead (`volumetricFog > 0.0`): `<= 0.5 ms` GPU time at 1080p on RTX 3080; stays under Wasm binary/artifact budgets (`npm run build && node scripts/artifact-budgets.mjs`).
  - Headless visual comparison stills (Daylight dormant, Backlight active, Low sun active, Two Trees / Forest Golden Hour) captured and inspected; all `telperion-render` shader validation tests (`shader_tests`), unit tests, and `scripts/gate.py` pass.

## Boundaries

- Pure WebGPU / WGSL in `crates/telperion-render` and UI wiring in `apps/studio` / `apps/landscape` (plus any TS bindings in `packages/render` if `SceneRow` types live there).
- No changes to `telperion-core` botanical growth laws, `telperion-materials` Path B math, or species presets.
- Zero species or template branches in renderer or `.wgsl` shaders (`STRATEGY.md`).
- No hardware ray-tracing APIs or external texture assets; must work across native wgpu and browser WebGPU (Chrome/Safari/Firefox).

## Decision Context

- Inspired by NVIDIA's `vk_forest_ray_tracing` (`shaders/postprocess/fog_raymarch.comp.glsl`, `shaders/renderer/fog_common.h`, `shaders/postprocess/compositing.comp.glsl`), adapted to WebGPU shadow maps + depth prepass so it lands immediately for the 500-tree WebGPU demo and Studio.
- Checked against `origin/master` (`03cec2999`): `crates/telperion-render/src/hdr.rs` currently uses a single quarter-res 9-tap Gaussian blur (`glow_size = (w/4, h/4)`), `crates/telperion-render/src/ssao.rs` already resolves half-res linear depth from the scene depth prepass, and `crates/telperion-render/src/scene/row.rs` defines the closed `SceneRow` parameter macro.
- Visual/shader PR: skip dedicated security review per project convention (2026-12-16); run code review on Piniburger Antigravity (`gemini-4-neon`) per operator preference (2026-12-17).

## Open Questions

- None; volumetric parameters default to `0.0` so existing neutral-daylight stills stay untouched while Backlight / Low sun / Golden Hour showcase the effect immediately.
