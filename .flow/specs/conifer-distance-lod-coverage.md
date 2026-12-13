# Spec: Conifer Distance LOD Optical-Area & Slender-Envelope Coverage

- **Status:** Open (Draft PR — do NOT merge; wait for owner review)
- **Branch:** `feat/conifer-distance-lod-coverage`
- **Owner request:** Daniel (13 Dec 2026): *"a problem with the spruce it becomes brown only from a certain distance. I think the needles don't render anymore?"* → approved fix (`"sure go"`).
- **Principle:** Zero species branches, zero new catalogue parameters (no wire-rank changes), continuous area-preserving LOD & thinning math across all camera distances in both standalone (`Renderer` / Tree Studio) and forest (`ForestRenderer` / Grove & Landscape).

## Problem Statement

On Norway spruce (and any conifer / slender needle shoot built through `build_conifer_frond` + `build_conifer_levels`), zooming out past ~12 m makes the foliage visibly thin out and turn predominantly brown:

1. **Level 1 (`mid_needles`) loses ~59% of needle optical area right at whole-tree distance (`~12–41 m` Studio, `~18–59 m` Forest):**
   - `build_conifer_levels` (`crates/telperion-core/src/pipeline/grow/spray_lod.rs`) currently emits:
     - `Level 3` (fine): `144` needles, `2,336` tris (`dev = 0.0`)
     - `Level 2` (coarse): `144` needles, `1,192` tris (`dev = 0.000678 m`)
     - `Level 1` (mid): only `36` needles (`i % 4 == 0` in `spray.rs:215`), widened only `1.65×` laterally (`spray_lod.rs:165`), `288` tris (`dev = 0.004984 m`).
     - `Level 0` (far): two crossed tapered planes, `8` tris (`dev = 0.016614 m`).
   - Optical area in Level 1 drops to `0.25 × 1.65 = 0.4125` (**−59%**) the instant `select.wgsl` (`THRESHOLD = 0.5 px`) switches from Level 2 to Level 1 at `depth ≈ 12 m`.
   - Worse, each Level 1 needle is only `~2.5 mm` wide (`0.07–0.15 px` on screen at `20–40 m`), missing MSAA/pixel sample centers while the brown woody twig underneath (`ribbon.wgsl:17`) is screen-space widened to `~0.92 px` solid brown!
2. **Level 0 (`far_plane`, `depth > ~41 m`) stays subpixel-wide and narrower than the shoot silhouette & twig ribbon:**
   - The crossed tapered planes (`spray_lod.rs:110-144`) are `~15 cm` long × `~2.8 cm` wide (`5.5:1` aspect), with `0.44` / `0.36` lateral half-widths that taper away near the tips and narrow below `0.4–0.7 px` across `40–90 m`.
   - Because `leaf.wgsl:82-91` (`leaf_kept` with `THIN_PIXELS = 2.0 px`) thins and enlarges solely by bounding-sphere diameter (`~16 cm`), a slender `5.5:1` element's width shrinks to `~0.35 px` and stays stuck subpixel at far distance (whereas broadleaves with `~1.5:1` aspect stay `~1.3 px` wide).

## Requirements

- **R1 — Area-preserving conifer mid-LOD (`Level 1`) & smooth transition into far-LOD (`Level 0`):**
  - In `crates/telperion-core/src/pipeline/grow/spray.rs` and `spray_lod.rs`, ensure `Level 1` conserves projected optical area against `Level 2`/`Level 3` (no 59% drop at `~12 m`! e.g., match optical area via needle stride + lateral width conservation, clamped cleanly to the fine shoot AABB, and/or tune `mid_dev` / `far_dev` so `Level 0`'s full shoot silhouette takes over before individual needles fall deep into subpixel dropout).
  - Ensure `Level 0` (`far_plane`) faithfully spans the shoot's real green foliage silhouette (conserving optical area against the full needle shoot from both side and oblique views so it cleanly covers the central woody twig axis at `depth >= switch distance` rather than letting the twig ribbon overwhelm it).
  - Preserve `Element::validate()`, `levels::nested()`, strict descending deviations, fine AABB enclosure (`conifer_composite_shoot_carries_far_mid_coarse_fine_lods`), `< 0.5 mm` attachment contact (`attachment_tests`), and disjoint-level forest geomorphing (`forest/arena/morph.rs` tests).
- **R2 — Continuous far-distance slender-element coverage (zero species branches):**
  - Audit `leaf_kept` / `select.wgsl` / `foliage.wgsl` / `forest_foliage_select.wgsl` / `forest_foliage.wgsl` for slender shoots at `depth = 20 m, 40 m, 80 m, 150 m, 300 m`.
  - If a slender element's projected minor-axis width drops deep below 1 px while its bounding-sphere diameter still passes `THIN_PIXELS`, make sure projected green coverage stays continuous and does not vanish into subpixel dropout — purely from geometry (element optical area / silhouette width), with zero species checks and zero regression on broadleaf trees (oak, beech, birch, palm, Telperion, Laurelin).
- **R3 — Quantitative CPU geometric & projected-coverage proof:**
  - Write deterministic unit tests in `telperion-core` (and shader/CPU math tests in `telperion-render`) measuring:
    1. Projected optical area of Norway spruce `Level 0`, `Level 1`, `Level 2`, `Level 3` from side, 45°, and top views — proving Level 1 and Level 0 stay within tight optical-area parity of Level 3 (no 59% mid-LOD hole!).
    2. Projected screen width & green-vs-wood coverage across distances `5 m, 15 m, 30 m, 50 m, 100 m, 200 m` for Norway spruce (both standalone `select.wgsl` and forest `forest_foliage_select.wgsl` math), showing continuous coverage with no sudden drop-to-brown cliff.
    3. Broadleaf presets (Oak, Beech, Birch, Palm, Telperion, Laurelin) unaffected in geometry/hashes where `ratio <= 7.5`.
- **R4 — Performance & budget preservation:**
  - `Level 0` must remain `<= 8` (or compact `<= 12`) triangles per shoot so forest rendering of 1,024+ spruces stays fast; verify triangle counts, Wasm budget (`node scripts/artifact-budgets.mjs`), and `compile_size` / `generation_limit_guard`.
- **R5 — Verification & Cross-Family Review:**
  - Run sub-second guards (`generation_limit_guard`, `compile_size`), focused `telperion-core` + `telperion-render` CPU tests (including `attachment_tests`, `uncapped_tests`, `morph`, `select`, `forest::foliage_select`), `telperion-core --no-default-features`, `telperion-wasm`, `npm run build`, `node scripts/artifact-budgets.mjs`, `npm run typecheck`, `npm test`.
  - Pass cross-family Main Codex (`gpt-6.3-astra`) review to `SHIP`.
  - Open Draft PR (unmerged) with `RESULT.md` in `.flow/evidence/conifer-distance-lod-coverage/RESULT.md` and wait for GitHub Actions CI green.

## Boundaries
- No new catalogue parameters or wire-rank changes.
- No species branches (`Preset::*` or species name checks).
- Local NVIDIA Vulkan ICD is currently unavailable until desktop reboot — do NOT pause `gno-serve.service` or run local Vulkan GPU tests; record the local GPU exclusion honestly in `RESULT.md` and rely on CPU optical-area/projected-coverage proofs + GitHub Actions CI.
