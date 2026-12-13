---
id: height-bark-maturation-and-shoot-radius
title: Height-graded bark maturation and unclamped shoot radius
---

# Height-graded bark maturation and unclamped shoot radius

## Context
The 5-species capability probe (`s-562`, Scots pine trial) identified two concrete bark-maturation limits:

1. **Artificial 0.1 m cap on `/material/shootRadius`:** In `crates/telperion-core/src/material/params.rs:64`, `shoot_radius` is bounded to `Bounds::closed(0.0, 0.1)` (tested at `crates/telperion-core/src/material/tests.rs:93`), refusing `0.16 m` when trying to extend thin/orange upper bark onto medium upper-crown boughs. By contrast, `/material/matureRadius` allows `Bounds::closed(0.0, 2.0)`.
2. **Radius-only bark maturation:** In `crates/telperion-render/src/shaders/wood.wgsl`, both young bark (`shoot.rgb`, driven by `u.shoot.w`) and old bark (`mature.rgb`, driven by `bark_age(in.radius)`) depend solely on local branch radius. Species like Scots pine (*Pinus sylvestris*), paper birch, and eucalypts change bark colour and fissure depth along the **height of the bole** (e.g., deeply fissured dark lower trunk transitioning to thin, flaking orange/pale upper trunk even where radius is still substantial).

## Requirements
- **R1 — Widen `/material/shootRadius` ceiling:**
  - Raise `shoot_radius` upper bound in `crates/telperion-core/src/material/params.rs` from `0.1` to `2.0` m (matching `mature_radius` and removing the artificial 10 cm clamp), updating `crates/telperion-core/src/material/tests.rs` and regenerated bindings/docs. Existing presets and values in `[0.0, 0.1]` remain **byte-identical**.
- **R2 — Continuous height-graded bark maturation (dormant at 0):**
  - Add continuous `/material/*` parameter(s) (dormant at `0.0`, zero species switches) that blend lower-bole mature bark (colour and furrow depth) toward upper-bole/young bark as a smooth function of height (`in.world.y`, e.g., `upperBarkHeight` / `upperBarkSpan` or height-weighted shift on the existing `bark_age` / `youth` transition) in `crates/telperion-core/src/material/params.rs` and `crates/telperion-render/src/shaders/wood.wgsl` (and any forest/CPU uniform packing that mirrors `wood.wgsl`).
  - At `0.0` (the default for all 8 shipped presets), rendered wood pixels are **byte-identical** to base.
  - When active (`> 0`), raising height along the trunk smoothly transitions lower fissured bark to thinner/brighter upper bark independently of branch radius, with consistent shading in both standalone hero and batched forest wood pipelines.
- **R3 — Verification & Proof:**
  - Unit tests in `telperion-core` (`material/tests.rs`) verifying `shootRadius = 0.16` and `2.0` are accepted, `> 2.0` is refused by name, and the new height-graded parameter(s) validate bounds and default dormant.
  - Shader/render tests confirming byte-identical output when dormant and measurable upper-vs-lower bole colour/relief separation on a single constant-radius trunk when active.
  - Regenerate `docs/parameters.md` and `src/browser/parameters.generated.ts`, pass both sub-second guards (`generation_limit_guard`, `compile_size`), Wasm/package budgets, cross-family review to `SHIP`, and CI.
  - Open an unmerged **Draft PR** (do NOT merge).

## Decision Context
- **Parameters:** Add `/material/upperBarkHeight` (`upper_bark_height`, wire `449`, check rank `111`, `[0.0, 100.0]` m, default `0.0`) and `/material/upperBarkSpan` (`upper_bark_span`, wire `450`, check rank `112`, `[0.0, 100.0]` m, default `0.0`), both read by `[Plan, Expand, Draw]` matching `matureRadius`/`matureSpan` and scaled in `Family::drawn_material()` by `supernatural.scale()`.
- **Blending law:** `h_age = 1 - smoothstep(upperBarkHeight, upperBarkHeight + upperBarkSpan, max(height, 0))` where `height` is tree-local rest height above foot (`position.y` passed via `Varying.radius_height.y` in hero `wood.wgsl` and `in.radius_depth_height.z` in batched `forest_wood.wgsl`). When `upperBarkHeight == 0`, `bark_age` reduces bit-for-bit to radius-only `bark_age(radius)`. When `upperBarkHeight > 0` and `matureRadius == 0`, `age = h_age` (pure height-graded bole). When both are `> 0`, `age = r_age * h_age` (lower thick bole is mature; thin low branches and thick upper bole yield to upper bark). `age` drives mature colour, furrow strength, parallax depth, and roughness identically in hero and forest shaders and at the stem base in `Inputs::grown`.
- **Uniform packing:** Hero `Uniforms::mature_radius` uses its two existing reserved slots `[mature_radius, mature_span, upper_bark_height, upper_bark_span]` (zero uniform size growth). Batched `ForestMaterialGpu` adds `bark_height: [f32; 4]` (`[upper_bark_height, upper_bark_span, 0.0, 0.0]`, 352 -> 368 bytes, 16-byte aligned) in `gpu_table.rs`, `forest_wood.wgsl`, and `forest_foliage.wgsl`.
- **Host rulings (2026-12-13):**
  - **S2 (declined):** Emitting `"upperBarkHeight": 0, "upperBarkSpan": 0` (+38 B/preset) in `src/browser/presets.generated.ts` is the expected, required additive single-catalogue serialization for new `/material/*` rows (matching all prior catalogue additions and the generated `Family` TypeScript interface). R1's byte-identity requirement applies to the 8 `presets/*.values` files and grown/rendered outputs when dormant (`0.0`).
  - **S3 (declined locally):** Local GPU render execution is blocked by the host NVIDIA Vulkan ICD (`/usr/lib/libGLX_nvidia.so.620.85.02` `vkCreateDevice` `ERROR_INITIALIZATION_FAILED` on `vulkaninfo --summary` and untouched `shoot_colour.rs`). Keep `height_bark.rs` compiled and validated locally; rely on GitHub Actions CI's `render` job to execute `height_bark`, `mature_bark`, and `shoot_colour` on the Draft PR.

## Owned paths
- `crates/telperion-core/src/material/`
- `crates/telperion-render/src/shaders/wood.wgsl` and its uniform/material packing in `crates/telperion-render/`
- `docs/parameters.md`, `src/browser/parameters.generated.ts`, `src/browser/presets.generated.ts` (regenerated)
