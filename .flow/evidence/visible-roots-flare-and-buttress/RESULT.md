# Visible Surface Roots, Flare Ridges, and Buttresses — Result

Spec: [visible-roots-flare-and-buttress.md](../../specs/visible-roots-flare-and-buttress.md)

## Summary

Implemented collar-driven, space-locked surface roots, flare ridges, and plank buttresses as seven continuous `/traits/roots/*` tree-space rows (wire IDs 446–452, linear blend, dormant at `plate = 0`), flowing through `Tree::roots` into the single `surface::Curve` / `surface::build` wood pipeline with zero new GPU buffers, zero extra per-point words, and zero species branches.

## Measured Deltas (seed 1, calibrated vs `plate = 0`)

| Case | Base curve pts | With roots | Curve Δ | Base tris | With roots tris | Tris Δ | Base ms (Wasm) | Roots ms (Wasm) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `ordinary` | 19,481 | 19,699 | +218 (+1.12%) | 306,826 | 320,946 | +14,120 (+4.60%) | 94.8 | 86.1 |
| `oregon-white-oak` (40) | 19,899 | 20,189 | +290 (+1.46%) | 325,106 | 338,556 | +13,450 (+4.14%) | 68.7 | 59.4 |
| `european-beech` (40) | 58,225 | 58,902 | +677 (+1.16%) | 913,874 | 944,464 | +30,590 (+3.35%) | 131.4 | 133.4 |
| `silver-birch` | 44,037 | 44,266 | +229 (+0.52%) | 660,682 | 670,058 | +9,376 (+1.42%) | 87.5 | 87.2 |
| `norway-spruce` | 128,284 | 128,506 | +222 (+0.17%) | 1,744,284 | 1,754,322 | +10,038 (+0.58%) | 219.6 | 207.6 |
| `date-palm` (`plate = 0`) | 7,626 | 7,626 | +0 (0.00%) | 305,040 | 305,040 | +0 (0.00%) | 20.5 | 21.6 |
| `telperion` | 232,936 | 237,992 | +5,056 (+2.17%) | 5,296,844 | 5,367,312 | +70,468 (+1.33%) | 1,085.6 | 1,070.8 |
| `laurelin` | 225,387 | 230,285 | +4,898 (+2.17%) | 5,122,128 | 5,191,262 | +69,134 (+1.35%) | 984.7 | 1,066.0 |
| `oregon-white-oak` (120) | 198,168 | 198,963 | +795 (+0.40%) | 3,253,584 | 3,270,432 | +16,848 (+0.52%) | 1,695.7 | 1,428.8 |
| `european-beech` (120) | 387,361 | 389,606 | +2,245 (+0.58%) | 6,221,598 | 6,268,554 | +46,956 (+0.75%) | 2,752.1 | 2,750.7 |

## Artifact Budgets (`node scripts/artifact-budgets.mjs`)

- `dist/telperion.wasm`: **985,380 bytes** (ceiling 1,338,000; 352 KB headroom)
- `dist/telperion.js`: **2,461 bytes** (ceiling 200,000)
- `dist/presets.js`: **89,516 bytes** (ceiling 200,000)
- `dist/field.js`: **1,269 bytes** (ceiling 16,000)
- `dist/voxelize.js`: **4,573 bytes** (ceiling 16,000)
- Growth path (`field.js`, `core.js`, `voxelize.js`, `telperion.wasm`): **289,042 Brotli bytes** (996,995 raw)

## Visual Evidence

Rendered natively on NVIDIA GeForce RTX 3080 (4x MSAA) with `crates/telperion-render/examples/headless.rs` and visually inspected:

- [roots-hero-sheet.jpg](roots-hero-sheet.jpg): Oak age 120 collar close-up, Beech age 120 ground-level grazing view, and Oak age 10 -> 40 -> 120 space-locked growth progression.
- [roots-presets-sheet.jpg](roots-presets-sheet.jpg): All 8 shipped preset collars (`ordinary`, `oregon-white-oak`, `european-beech`, `silver-birch`, `norway-spruce`, `date-palm` dormant at `plate = 0`, `telperion`, `laurelin`).
- Raw full-resolution PNGs sit in ignored `raw/`; hero stills and sheets are also copied to `/tmp/telperion-gallery/roots/`.

Visual QA catches resolved during iteration:
1. Forked secondary roots initially inherited parent ridge height, compressing smaller children through `root_oval_load` into thin vertical fins; fixed by computing each fork's elevation from its own `(a_child, b_child)` with rounder secondary aspect.
2. Ring 0 anchor moved to `0.05 * r0` with an intermediate `0.48 * r0` collar sweep so no start-cap pokes out of the tapering trunk wall.
3. Parent post-fork area conservation now ramps smoothly across the fork shoulder instead of stair-stepping in one ring, and `child_reach` scales by fork presence `p_f` so newly emerging forks never stretch into thin needles.
4. Multi-scale space-locked sinuosity and per-root reach variation break symmetrical starburst silhouettes while preserving exact age-10 -> 40 -> 120 prefix locking.

## Verification & Gate (`telperion-heavy 8 --threads 4 -- python3 scripts/gate.py --full` on `01a94b556`)

- `cargo fmt --all --check`: passed.
- `package` (22 s): **GREEN** (`dist/telperion.wasm` 985,380 B <= 1,338,000 B; growth path 289,042 Brotli B).
- `rust-core` (incl. `pipeline::roots::tests` 8/8, `colliders::tests` 7/7, `generation_limit_guard` 2/2, `catalogue_identity` 5/5, `parameter_reference` 2/2, `preset_values` 5/5, and `--no-default-features` 152/152 in 86 s): **GREEN**.
- `rust-wasm` (incl. `telperion-export` GLB/rig/collider roundtrips 16/16): **GREEN**.
- `rust-tune`: **GREEN**.
- `node` (40/40 Vitest files, 334/334 tests + `tsc --noEmit`, 135 s): **GREEN**.
- `rust-render` (test pool 284 s vs 1,560 s budget): 10/1,032 workspace tests failed locally — all 10 due to NVIDIA driver `620.85.02` concurrent GPU device refusal (`Parent device is lost`):
  - `telperion-render`: `forest::streaming::tests::prewarmed_sapling_glides_only_when_full_packing_ends`
  - `bark_detail`: `relief_moves_the_light_while_every_wood_mesh_byte_holds`
  - `bark_occlusion`: `the_darkened_side_of_a_furrow_follows_the_sun`, `the_row_at_zero_leaves_the_frame_exactly_as_it_was`
  - `bark_resolution`: `grazing_trunks_agree_with_a_box_reduction_at_half_resolution`
  - `bark_structure_colour`: `each_structure_colour_row_changes_the_picture_and_moves_no_wood`
  - `shadow`: `every_preset_has_default_casters_fixed_under_orbit_and_row_changes`
  - `smooth_bark`: `each_smooth_layer_changes_the_close_up_and_moves_no_wood`, `the_smooth_barks_hold_the_resolution_and_redraw_contracts`
  - `concurrent_request`: `devices_asked_for_at_once_all_arrive`
  - All root, wind, Landscape slope retraction, WGSL shader validation, and `compile_size` tests in `telperion-render` passed (12/12). GitHub CI `render` will verify full `rust-render` on push.

## Independent Cross-Family Review (`codex/gpt-6.3-astra`)

- `Flow-Review: f704e90e1448f4a2221d2ba3cf6ce936c1eaf89b NEEDS_WORK round=1 by=codex/gpt-6.3-astra family=other lenses=3/3 declined=-`
- `Flow-Review: a529cd3bed6a7b1170048d44c9c7ad166756fc9c NEEDS_WORK round=2 by=codex/gpt-6.3-astra family=other lenses=1/1 declined=-`
- `Flow-Review: 174009e7b23b206ee44f5eeb6a956e92a66e16a1 NEEDS_WORK round=3 by=codex/gpt-6.3-astra family=other lenses=1/1 declined=-`
- `Flow-Review: d147f5d51a675e2506300c0bac1b331a237c1ffe NEEDS_WORK round=4 by=codex/gpt-6.3-astra family=other lenses=1/1 declined=-`
- `Flow-Review: 01a94b556c5ac4f29679a28ce3ba26748e2cd3f6 SHIP round=5 by=codex/gpt-6.3-astra family=other lenses=1/1 declined=-`
