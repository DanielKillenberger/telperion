# fn-389 — Uncapped foliage and whole-tree prefix LOD (Rung A)

## Summary

Removed the artificial `MAX_INSTANCES = 32_000` leaf instance ceiling (`AGENTS.md`, "No artificial limits") and shipped Rung A of the unique-forest LOD ladder:

1. **Uncapped botanical foliage & S1 scale invariance (`telperion-core`)**
   - Deleted `MAX_INSTANCES = 32_000` from `pipeline/grow/foliage_pack.rs` and `grow/mod.rs`; replaced with botanical shootlet grouping constant `SHOOTLET_TARGET_AREA = 0.0075` in `grow/spray.rs`.
   - Restored exact S1 supernatural scale invariance in `place_carried_sprays` and `foliage/plan/carried.rs` (`0.1×` and `100×` keep identical leaf count and exact `s²` optical leaf area).
   - Enforced fallible `try_reserve_exact` allocations returning `Error::Memory` by name, while retaining explicit caller `/canopy/maxInstances` refusal (`Error::ResourceLimit`).

2. **Deterministic 3D Morton + golden-ratio stratified prefix order (`pipeline/foliage/prefix.rs`)**
   - Reorders emitted leaf crowns (with lockstep `owners` and `unquantised`) along a 48-bit 3D Morton curve visited with a coprime golden-ratio stride. Leaves flower/organ inflorescences untouched (`unit_rachis` contiguity preserved).
   - Measured worst 3D octant coverage error across 6 presets:
     - `OregonWhiteOak` (`30,571`): `0.7%` at 25%, `2.8%` at 6%, `5.0%` at 2%
     - `EuropeanBeech` (`50,818`): `3.4%` at 25%, `4.6%` at 6%, `6.2%` at 2%
     - `SilverBirch` (`38,698`): `6.9%` at 25%, `6.1%` at 6%, `9.4%` at 2%
     - `NorwaySpruce` (`38,721`): `1.9%` at 25%, `2.2%` at 6%, `3.7%` at 2%
     - `DatePalm` (`6,554`): `3.0%` at 25%, `17.1%` at 6%, `10.2%` at 2%
     - `Laurelin` (`12,306` at 40y / `151,472` at 80y): `1.1%` at 25%, `4.5%` at 6%, `20.7%` at 2%

3. **Static coarse wood prefix (`Curve::coarse_prefix`)**
   - Emits closed watertight static tubes (`ribbons.is_empty()`, exact manifold edge count `2` per undirected edge, non-trunk ground clearance preserved, `vertex_runs` aligned with vertices) for runs with `largest_radius >= min_radius` within `error_m` world-space metres.
   - Refuses precision below `MOST_SIDES`/`MOST_PIECES` with `Error::InvalidInput`, checks `u32` vertex bounds, and reserves all plan and output buffers fallibly with `try_reserve_exact`.
   - Measured static triangle counts (`error_m = 0.02 m` at `3 cm` cutoff / `0.04 m` at `6 cm` cutoff):
     - `OregonWhiteOak`: `10,296` tris (`3 cm`) / `3,354` tris (`6 cm`)
     - `EuropeanBeech`: `14,082` tris (`3 cm`) / `4,476` tris (`6 cm`)
     - `SilverBirch`: `12,120` tris (`3 cm`) / `3,606` tris (`6 cm`)
     - `NorwaySpruce`: `28,710` tris (`3 cm`) / `1,668` tris (`6 cm`)

4. **Area-preserving foliage prefix LOD & shadow prefix (`telperion-render`)**
   - Added `Renderer::set_foliage_prefix`, `foliage_prefix_share`, and `foliage_active_instances`.
   - `Select::dispatch` dispatches only `active_instances.div_ceil(256)` workgroups, passes `instances = active` and `box_extent.w = realized_share` (zero uniform struct growth), aligns `MIN_PREFIX_SHARE = 1e-4` across CPU/WGSL, matches `select.wgsl` placement-origin depth and enlarged frustum bounds identically to `foliage.wgsl`, clamps effective shadow caster stride cleanly when `active < stride`, and folds skipped tail instances into the unseen bucket in `Select::counted()`.

## Measured 1080p RTX 3080 GPU Timings (`prefix_lod_verify`)

| Preset | Total Leaves | Prefix | Active | Vegetation p50 | Selection p50 | Total p50 |
|---|---:|---:|---:|---:|---:|---:|
| `EuropeanBeech` | `50,818` | `1.00` | `50,818` | `3.248 ms` | `0.008 ms` | `4.094 ms` |
| `EuropeanBeech` | `50,818` | `0.25` | `12,705` | `2.373 ms` | `0.008 ms` | `3.218 ms` |
| `EuropeanBeech` | `50,818` | `0.06` | `3,050` | `1.946 ms` | `0.007 ms` | `2.795 ms` |
| `EuropeanBeech` | `50,818` | `0.02` | `1,017` | `1.812 ms` | `0.008 ms` | `2.658 ms` |
| `OregonWhiteOak` | `30,571` | `1.00` | `30,571` | `0.869 ms` | `0.011 ms` | `1.575 ms` |
| `OregonWhiteOak` | `30,571` | `0.25` | `7,643` | `0.766 ms` | `0.011 ms` | `1.471 ms` |
| `OregonWhiteOak` | `30,571` | `0.06` | `1,835` | `0.716 ms` | `0.011 ms` | `1.420 ms` |
| `OregonWhiteOak` | `30,571` | `0.02` | `612` | `0.671 ms` | `0.011 ms` | `1.377 ms` |
| `NorwaySpruce` | `38,721` | `1.00` | `38,721` | `6.057 ms` | `0.008 ms` | `7.070 ms` |
| `NorwaySpruce` | `38,721` | `0.25` | `9,681` | `2.686 ms` | `0.008 ms` | `3.696 ms` |
| `NorwaySpruce` | `38,721` | `0.06` | `2,324` | `1.825 ms` | `0.008 ms` | `2.835 ms` |
| `NorwaySpruce` | `38,721` | `0.02` | `775` | `1.498 ms` | `0.008 ms` | `2.512 ms` |

## Visual & Package Verification

- Inspected all 9 raw comparison strips under `.flow/evidence/fn-389-uncapped-foliage-and-whole-tree-prefix/raw/` (`100% / 25% / 6% / 2%` hero across 6 presets + `5×` far distance on oak, beech, spruce): at `5×` distance, `6%` prefix and `auto` are visually indistinguishable from `100%` with intact silhouettes and shadows; automatic distance prefix holds `DatePalm` at `1.0` at `5×` distance so large leaflets never over-enlarge.
- Wasm/JS checks: `dist/telperion.wasm` `894,858 B` (ceiling `1,338,000 B`), `dist/telperion-render.wasm` `1,824,904 B` (ceiling `3,700,000 B`), `test:dist` 24/24 passed (Telperion `127–138 MiB`, Laurelin `123–134 MiB`, ceiling `3,584 MiB`), `test:bindings` 10/10 passed.
- Codex review (`gpt-6-astra`): Round 1 (`NEEDS_WORK`, 6 items) -> Round 2 (`NEEDS_WORK`, 2 items) -> Round 3 (`NEEDS_WORK`, 1 item) -> Round 4 **`SHIP`**.
