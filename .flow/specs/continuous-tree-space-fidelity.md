---
id: continuous-tree-space-fidelity
title: Continuous tree-space material atlas, baseline and integrated polish
after: [hierarchical-foliage-cluster-lod]
---

## Goal

Give standalone Hero and the forest one procedural material evaluator per surface. Daniel requested an unchanged Stage 0 picture and a stable interface so the bark and foliage tracks can work independently.

## Acceptance Criteria

- **R1** One cache per surface per renderer. Match only the bake inputs below. Equal tuples share a slice. Changing a colour alone allocates no slices. Different blade anatomy selects another leaf slice even at equal outer dimensions.
- **R2** Bind both pairs in every lit tree path. Allocate all ten mips, release replaced arrays and bind groups, reuse retired slots on streamed changes, and restore one layer per surface on clear. Charge allocated texels to forest totals and report Hero texels. Exceeding the device array limit returns a named error with required and permitted bytes.
- **R3** Neither species nor parameter hashes, layer IDs, draw order or tree IDs may seed detail. A 0.01 change can miss the cache but must move detail continuously. Stage 0 bakes constants and samples nothing. Later tracks must compare fixed-UV walks at 0.01 steps, identical inputs in different slots, Hero and forest agreement, and close and moving views before enabling their surface.
- **R4** Compare the 13 one-tree stills byte for byte with the base, run the two guards, conformance, render library, forest and forest_continuity checks, and exercise streamed replacement directly. [Evidence](../evidence/continuous-tree-space-fidelity/SUMMARY.md).
- **R5** R2 restores the independent blade grain colour response and verifies bark and lichen through the production atlas. Both draws share the lighting changes. Woody elbows carry their child sockets and each ring resolves the furrows its radius supports. See [R2 acceptance](continuous-tree-space-r2.md) and [R2 evidence](../evidence/continuous-tree-space-fidelity/SUMMARY.md#r2-integration).

## Frozen interface

Lit fragment group 2 keeps 0 shadow depth and 1 comparison sampler. Forest batches also keep 2 near depth and 3 near uniform. Hero leaves those two free. The following names are in common.wgsl. Each texture is a filterable linear RGBA8Unorm texture_2d_array<f32>, 512² through 1².

| Binding | Name | RGBA | Neutral bytes |
|---|---|---|---|
| 4 | bark_atlas_a | tangent normal XY, height, cavity visibility | 128 128 128 255 |
| 5 | bark_atlas_b | roughness, lichen mask, grain, micro-variation | 128 0 128 128 |
| 6 | leaf_atlas_a | blade normal XY, vein relief, thickness | 128 128 0 255 |
| 7 | leaf_atlas_b | signed roughness and pigment grain, mottle, margin mask, normal variance for Toksvig | 128 128 0 0 |
| 8 | bark_repeat | trilinear repeat, anisotropy 4 | |
| 9 | leaf_clamp | trilinear clamp to edge, anisotropy 4 | |

Neutral bytes describe the historical Stage 0 initialization. In R2 the two leaf B detail channels decode as (value − 128/255) / 0.49. Cuticle gloss applies at draw time, so gloss alone cannot split the cache. Leaf A stores optical depth t as t/(1+t). Leaf B stores eight times the normal variance.

Centred channels use 128 as zero. The last vec4<u32> of ForestMaterialGpu (offset 336, stride 352, alignment 16) and Hero Uniforms is atlas_layers. X is bark_atlas_layer, Y is leaf_atlas_layer, ZW reserved zero. Standalone uses (0,0). Read mat.atlas_layers or u.atlas_layers respectively. Cast the relevant component to i32 for textureSample.

Each bake consists of material_bake.wgsl and one of bark_bake.wgsl or leaf_bake.wgsl, compiled separately. Implement exactly `fn evaluate(uv: vec2f, footprint: vec2f, p: BakeInputs) -> SurfacePair`. UV is at texel centre and footprint the reciprocal mip size. Return A and B as vec4f. Compute group 0 binds the 48-byte uniform at 0 and write-only rgba8unorm 2D views of one layer and mip at 1 and 2. No cache identity crosses that boundary. Noise uses a stable UV lattice with continuous physical modulation. Never bitcast parameters into seeds.

| Input | Bark | Leaf |
|---|---|---|
| p.x | ridge_scale, plate_scale, furrow_strength, mature_furrow_strength | vein_scale, vein_contrast, thickness, reserved zero |
| p.y | bark_roughness, roughness_detail, cavity_strength, bark_grain_scale | blade_grain_scale, blade_grain_strength, margin_width, blade_mottle_scale |
| p.z | bark_grain_strength, lichen_scale, lichen_coverage, bark_mottle_scale | blade Y, X, Z spans in metres and section_roundness |

The CPU leaf key also fingerprints the biological unit, sections, blade positions, triangle indices and blade coordinates. It excludes the simplification ladder. Hand-built elements without an anatomy range use the full element. The fingerprint is CPU-only. Both tracks keep their input lists equal to the physical quantities they use.

Rust API in crates/telperion-render/src/material_atlas.rs, with Layers = [u32; 2] and Inputs holding 12 f32 values and CPU geometry identity.

```rust
fn anatomy(element: &Element) -> Result<Anatomy>
fn bark::inputs(m: &MaterialParams) -> Inputs
fn leaf::inputs(m: &MaterialParams, anatomy: Anatomy) -> Inputs
fn MaterialAtlas::new(gpu: &Gpu) -> Self
fn assign(&self, gpu: &Gpu, m: &MaterialParams, blade: Anatomy, old: Option<Layers>) -> Result<Assignment>
fn commit(&mut self, gpu: &Gpu, a: Assignment) -> bool
fn hero(&mut self, gpu: &Gpu, m: &MaterialParams, blade: Anatomy)
fn clear(&mut self, gpu: &Gpu)
fn live_layers(&self) -> [usize; 2]
fn bytes(&self) -> u64
fn Renderer::material_atlas_bytes(&self) -> u64
fn ForestRenderer::material_atlas_layers(&self) -> [usize; 2]
fn ForestRenderer::gpu_bytes(&self) -> ForestMemory
```

Worker wire version 2 carries the same 24-byte Anatomy descriptor as the native path, preserving existing morph geometry. Keep the worker and consumer on the same build. Pack Assignment.layers before committing. Only commit a successful pack. A true result means refresh wide, near and batch groups. Both shadow paths share the same arrays. ForestMemory.material_atlas includes spare capacity and all mips, as does total.

## Boundaries

Paths are relative to crates/telperion-render/src unless they start with crates/.  Stage 0 freezes layout, group construction, shader assembly, scene, material_atlas.rs, material_atlas/pair.rs and shaders/material_bake.wgsl. Leave shared files and this spec alone during parallel work. Each track writes its own follow-up spec and tests.

| Exclusive owner | Paths |
|---|---|
| Track 1 organic wood | crates/telperion-core/src/pipeline/surface/, curve.rs, curve/, forest/curve_arena.rs and its directory, shaders/curve*.wgsl and shaders/forest_curve.wgsl |
| Track 2 distinct trees | crates/telperion-core/src/pipeline/grow/ |
| Track 3 bark | material_atlas/bark.rs, shaders/{bark_bake,bark,plates,smooth,wood,forest_wood}.wgsl, wood.rs |
| Track 4 foliage | material_atlas/leaf.rs, shaders/{leaf_bake,foliage,forest_foliage,transmission,canopy}.wgsl, foliage.rs |

Stage 0 excluded shading, growth changes and full forest captures. The operator authorized one full capture each for R1 and R2 after small checks. No push or PR.

## Decision Context

The existing 21 material vectors all have consumers. Appending one aligned vector avoids a second lookup and preserves all field offsets. The same evaluator runs at each mip so a track can filter using footprint. Each pair occupies 2,796,200 bytes per allocated layer and grows geometrically up to the real device limit. A neutral atlas occupies 5,592,400 bytes excluding driver padding and transient commands. Main Codex gpt-6.3-astra high built this branch as requested.

## Friction

Cold compilation and shared memory admission delayed capture. Reuse the built example for every pose. The built-in browser lacked WebGPU, so use the existing Vulkan runner for telemetry. Queueing the five tests together amortizes the additional four-minute wait for a slot. These delays are local setup.

R2 foliage, bark and wood shared the local queue. Batch checks and captures per track and stagger GPU measurements. This is an operational scheduling issue. The foliage track logged about two minutes of waits, wood about three, and bark shared the queue without a separate duration. The isolated live runner completed after interrupted terminal sessions. See the [track dispositions](../evidence/continuous-tree-space-fidelity/SUMMARY.md#r2-integration).

## Digest

Tracks 1 and 2 own surface geometry and growth. Tracks 3 and 4 have separate shader entry files and no shared edits. Stage 0 requires neutral pictures, independent cache keys, streamed reuse and exact byte accounting. R1 integrates the surfaces. R2 tests live bark, filters foliage and shapes wood under the same layout. R2 averaged 11.518375 ms but missed the 1,100 MiB valley budget at 1,198.61 MiB. Wood accounts for 108.81 MiB of the increase over R1. The atlas remained at 22,369,600 bytes.
