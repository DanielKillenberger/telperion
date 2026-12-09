---
id: fn-389-uncapped-foliage-and-whole-tree-prefix
title: Uncapped foliage and whole-tree prefix LOD
---

# Uncapped foliage and whole-tree prefix LOD

## Goal

Remove the artificial `MAX_INSTANCES = 32_000` leaf instance cap (`AGENTS.md`, "No artificial limits") and ship **Rung A** of the unique-forest LOD ladder:

1. **Uncapped botanical foliage** with exact supernatural scale invariance (S1) and fallible memory refusal by name (`try_reserve_exact`).
2. **Deterministic whole-tree stratified prefix ordering** for foliage (`Instances::leaves` + lockstep motion owners) so any prefix `0..k` covers the full 3D crown evenly.
3. **Area-preserving foliage prefix LOD** in `telperion-render` (automatic lossless distance prefix + explicit caller prefix share, skipping tail compute work and memory reads) and **static coarse wood prefix extraction** (`Curve::coarse_prefix`) in `telperion-core`, verified visually and numerically on 1 tree across presets before moving to Rung B (8-tree forest).

## Design

### R1 — Remove `MAX_INSTANCES = 32_000` and restore S1 scale invariance

- Delete `MAX_INSTANCES = 32_000` from `crates/telperion-core/src/pipeline/grow/foliage_pack.rs` and its re-export in `grow/mod.rs`.
- Replace `240.0 / (MAX_INSTANCES as f64)` in `pipeline/stage.rs` and `pipeline/foliage/plan/carried.rs` with `pub(crate) const SHOOTLET_TARGET_AREA: f64 = 0.0075;` (the 75 cm² composite twiglet/shootlet optical grouping scale — not a per-tree ceiling).
- In `place_carried_sprays`:
  - Compute uncapped `budget` from `crown.total_leaf / elem_area` (invariant to `crown.scale`, matching S1), clamped only below at `1` and refusing non-finite/overflowing counts or counts exceeding caller-supplied `canopy.max_instances` (`Error::ResourceLimit("foliage instance budget")`).
  - Use `try_reserve_exact` for both `instances.leaves` and `owners`, returning `Error::Memory { store, needed }` on allocation failure.
  - Scale broadleaf sprays by `sc_unit * (eff_raw[bi] / (elem_area * sum_j2.max(1e-9))).sqrt().clamp(0.25, 32.0)` so natural species sit at ~1.0× botanical size, Telperion/Laurelin sit at exact `3.0×` scale (~114k–117k sprays), and S1 scale tests (`0.1×` and `100×`) preserve identical leaf count with exact `s^2` optical area.
- In `foliage/plan/carried.rs`: compute `b_count = (b.eff_leaf / unit_area).ceil().max(1.0) as u32` (invariant to `carried.scale`, since `blade` already scales with `sc`).
- Update `docs/generation-limits-inventory.json` and `crates/telperion-core/src/supernatural/scale_tests.rs`.

### R2 — Deterministic whole-tree stratified prefix ordering for foliage

- Add `crates/telperion-core/src/pipeline/foliage/prefix.rs` exposing `pub(crate) fn order_prefix(instances: &mut Instances, owners: Option<&mut Vec<u32>>) -> Result<()>`.
- Extract 16-bit quantized `(x, y, z)` from each packed `Leaf` (`[u32; 3]`), compute its 48-bit 3D Morton code `morton3d(x, y, z)`, stably sort `0..N` by `(morton, orig_idx)`, and permute via golden-ratio stride `step ≈ round(N * 0.6180339887498949)` with `gcd(step, N) == 1`: output slot `j` gets `morton_order[(j as u128 * step as u128 % N as u128) as usize]`.
- Keep `instances.leaves`, `instances.unquantised` (when present), and `owners` (when `Some`) in exact lockstep using fallible `try_reserve_exact`.
- Call `foliage::order_prefix` in `pipeline/drawn.rs` for all leaf crowns (cauline, rosette, and merged), leaving `organ` flower inflorescences untouched so `unit_rachis` contiguity holds.

### R3 — Area-preserving foliage prefix LOD (`telperion-render`) & `Curve::coarse_prefix` (`telperion-core`)

- **`telperion-render`:**
  - Add `Renderer::set_foliage_prefix(&mut self, share: Option<f32>)` (default `None` = automatic lossless distance prefix; `Some(s)` clamps finite `s` to `[1e-4, 1.0]`, invalidates selection and shadow caches).
  - In `Select`: record `max_leaf_scale` and crown sphere at `submit()`, compute `active_instances` and `realized_prefix_share = active_instances / total_instances` at `dispatch()` (leaves only; organs stay `1.0`), dispatch only `active_instances.div_ceil(256)` workgroups, write `u.instances = active_instances` and `u.box_extent.w = realized_prefix_share`, and add `total_instances - active_instances` into the unseen bucket in `Select::counted()` so `counts.iter().sum() == total_instances`.
  - Pass `realized_prefix_share` in `scene::Uniforms::leaf_box_extent[3]` (unused `.w` slot, zero struct growth).
  - Update `select.wgsl` and `foliage.wgsl` so `kept = min(prefix_keep, leaf_kept(across))` with no double-thinning (`raw_kept < prefix_keep && leaf_draw_rank(words) >= raw_kept / prefix_keep`) and enlargement `1.0 / sqrt(kept)`.
  - Update foliage shadow pass (`shadow.rs`, `foliage.rs`, `lib.rs`) to cast from `0..active_instances` with effective caster scale `sqrt(stride / realized_prefix_share)` so shadow density matches and tail placements are never read.
  - Keep all `.wgsl` files free of anatomy words (`conformance.rs`).
- **`telperion-core`:**
  - Add `pub struct CoarseWood { pub mesh: Tessellation, pub vertex_runs: Vec<u32> }` and `Curve::coarse_prefix(&self, min_radius: f64, error_m: f64) -> Result<CoarseWood>` in `pipeline/surface/curve/tessellate.rs` (re-exported from `surface`).
  - Emits closed static tubes (zero ribbons) for runs with `largest_radius >= min_radius` within `error_m` world-space metres, preserving non-trunk ground clearance and recording each vertex's run index in `vertex_runs`.

### R4 — Verification, stills, GPU metrics, and full CI gate

- Unit and GPU integration tests covering uncapped leaf counts, S1 invariance, octant coverage uniformity across `100% / 25% / 6% / 2%` prefixes, `Curve::coarse_prefix` watertightness/monotonicity, and prefix LOD visual coverage continuity.
- Headless verification stills + GPU `measure()` timings across oak, beech, birch, spruce, palm, and Laurelin at near & far distances and prefix shares (`1.0`, `0.25`, `0.06`, `0.02`), inspected directly by the host.
- Pass `generation_limit_guard`, `compile_size`, `conformance`, Codex review, Wasm `test:dist` / `test:bindings`, and the full local CI gate (`scripts/gate.py`).
