---
id: unified-botanical-phenology-and-staggered-leaf-phases
title: Unified Botanical Phenology and Staggered Leaf Phases
---

## Goal

Give Telperion one unified, continuous botanical phenology and leaf-phase law — fixing both the Yoshino Cherry spiky-leaf cluster defect and broken/flat seasonal transitions — with zero extra per-instance GPU memory, zero extra draw calls, and zero species switches.

Verified defects this resolves on `master` (`fbb85fe70`):
1. **Unscaled metric vertex curl (`crates/telperion-materials/src/shaders/material_math.wgsl:701-756`):** `leaf_surface_curl` hardcodes `amp_long = 0.068` (6.8 cm) and `amp_trans = 0.030` (3.0 cm) in fixed metres and `foliage.wgsl:176-178` extrudes vertices without scaling by blade length. On `yoshino-cherry.values` (`length = 0.0146 m`, `width = 0.0079 m`, `axialSegments = 3`, `leafFormVariation = 0.66`), every tiny blade explodes to ~3× its own size into razor-sharp polyhedral spikes.
2. **Hysteranthous spring-bloom workaround in `yoshino-cherry.values`:** Real *Prunus × yedoensis* leaves are 6–15 cm × 4–7 cm and open *after* blossoms. Because presets lacked seasonal leaf-phase coupling, `/element/length = 0.0146` baked tiny emerging buds permanently into the species, breaking both close-ups and summer/autumn foliage.
3. **Broken autumn colouring on carried crowns (`crates/telperion-core/src/pipeline/grow/convert.rs:1132-1135`, `foliage_pack.rs:689-703`):** `SeasonPose::at_age` computes `season.colouring` but never passes it into `CarriedCrown`, and `place_carried_sprays` never marks leaves for autumn senescence/colouring. Since `leaf_face` multiplies `withered * u.leaf_dead.w`, carried-crown deciduous trees stay green until leaves abruptly disappear.
4. **Misaligned clocks & uncoupled blooms (`convert.rs:217-239`, `mesh.rs:331-335`):** `SeasonPose::at_age` uses hardcoded calendar dates with `0.0 = summer`, while `BloomParams` (`opens = 0.23`) uses `0.0 = winter/Jan 1`; furthermore `GrowthSession::drawn_with_season` builds `Request::drawn()` with `season: None`, leaving flowers frozen year-round during seasonal playback.
5. **Single flat dead-colour blend:** `leafDeadRgb` is overloaded for both brown dead palm skirts and vivid autumn colour, with no distinction between spring flush, staggered sunlit-first carotenoid/anthocyanin autumn colour, and dry brown pre-abscission curl.

## Acceptance Criteria

1. **Proportional `leaf_surface_curl` across WebGPU, Forest, and UE5 (`crates/telperion-materials/src/shaders/material_math.wgsl`, `foliage.wgsl`, `forest_foliage.wgsl`, `plugins/unreal/Telperion`):**
   - `leaf_surface_curl` and `leaf_surface_curl_slopes` scale `amp_long` and `amp_trans` proportionally to the blade's physical span (`length(sheet.xyz)` / element length) rather than fixed metres, calibrated so an ~0.12 m broadleaf blade keeps its existing graceful curl amplitude while 0.015 m emerging buds and small shrub leaves deform smoothly with zero spike distortion.
   - Unit/shader parity tests verify proportional scaling and finite analytical slopes down to 0.005 m blades and across WebGPU Studio, Forest, and UE5 `TelperionMaterialMath.ush`.
2. **Unified Continuous Annual Phenology Clock (`tau in [0, 1)`):**
   - Align shoot elongation, leaf budburst/expansion, flowering (`bloom.opens`/`lasts`), fruiting, autumn senescence, and abscission on one continuous annual cycle (`0.0` = mid-winter dormancy → spring → `0.5` = full summer → autumn → `1.0` = winter), with continuous developmental parameters (dormant at defaults, zero species switches):
     - Leaf phenology timing (`budburst`, `senescence` onset/duration, and optional default viewing phase or clean coupling with `age` / `seasonAdvance`) so hysteranthous species can naturally open flowers *before* leaves expand while still owning botanically true mature summer leaves.
   - `GrowthSession::drawn_with_season` passes the aligned annual `season` to `Request.season` so flowers and fruit open, peak, fade, and set fruit in true synchrony with leaves across Studio's "play the year", FFI, and native renders.
   - Integer ages (`age = 40.0`, etc.) continue to evaluate cleanly at each species' canonical display phase (summer for non-hysteranthous trees; spring peak bloom for Yoshino Cherry when configured via continuous phenology parameters, NOT a species check).
3. **Zero-Byte Per-Leaf Developmental Phase (Shared CPU/GPU Deterministic Law):**
   - Add **zero** extra per-leaf GPU instance bytes and **zero** extra draw calls.
   - Derive a continuous per-leaf senescence progress `p_leaf in [0, 1]` identically on CPU (`foliage_pack.rs` for abscission) and GPU (`material_math.wgsl` / `foliage.wgsl` / `forest_foliage.wgsl` / UE5 `TelperionMaterialMath.ush` for shading) from existing per-instance deterministic seed + volumetric `sky_visibility` + tree-level phenology uniforms:
     - **Spring flush (`flush > 0`):** Subtle tighter midrib fold + young-tissue flush warmth (building continuously on existing `leaf_flush`) maturing smoothly as `leaf_expansion -> 1.0`.
     - **Staggered autumn senescence (`p_leaf`):** Sunlit outer/upper leaves (`sky_visibility` high) break down chlorophyll first while shaded interior leaves lag naturally; progression moves continuously through carotenoid gold / sunlit anthocyanin orange-crimson (driven by continuous pigment parameters, keeping brown dead skirts independent of living autumn foliage!) toward dry matte brown (`leaf_dead_rgb`), reduced cuticle gloss, reduced transmittance, and subtle dry-edge curl.
     - **Correlated abscission (`foliage_pack.rs`):** A carried-crown leaf sheds only after its deterministic `p_leaf` crosses its abscission threshold — so coloured/brown outer leaves shed progressively while green inner leaves never randomly pop out first. Evergreens (`leaf_years > 1`) retain needles through winter, shedding only aged cohorts.
4. **Restore Real Botanical Leaves on Yoshino Cherry (`crates/telperion-core/presets/yoshino-cherry.values`):**
   - Replace the `1.46 cm × 0.79 cm` bud workaround with real elliptic serrate cherry leaves (`~10–12 cm × 4.5–5.5 cm`, adequate `axialSegments >= 5`) and continuous spring phenology timing (`bloom.opens` before `budburst`) so:
     - Default spring view shows lush pink blossoms with smooth, small unfurling bronze-green leaves (zero spikes at 2.4× macro!).
     - Summer view shows a full glossy green serrate cherry canopy.
     - Autumn view shows staggered gold/orange-crimson foliage shedding smoothly into bare winter with zero flowers in winter.
   - Update generated TypeScript preset tables (`src/browser/presets.generated.ts` or equivalent pipeline generator) so package/Studio parity tests pass.
5. **Visual Proof & Verification:**
   - Render native RTX 1080p / 900×900 visual QA stills covering:
     - Yoshino Cherry macro close-up at spring bloom (proving zero spiky clusters!), full summer leaf, and staggered autumn.
     - Japanese Maple and Oregon White Oak across **Spring flush → Summer → Mid-Autumn (staggered sunlit crimson/gold over green interior!) → Late-Autumn partial shed → Bare Winter** + evergreen Norway Spruce remaining green in winter.
   - Inspect every proof image directly and verify no regression in FPS, memory, or Wasm/Three.js artifact size budgets.
   - Pass narrow guards (`generation_limit_guard`, `compile_size`), affected core/render/FFI/node tests, and the local gate (`telperion-heavy 8 --threads 4 -- python3 scripts/gate.py`).

## Boundaries

- **Single pipeline & botanical principles (`AGENTS.md`, `docs/principles.md`):** Every new parameter must be a continuous developmental cause or pigment propensity, dormant at its default, with zero species/template branches in generator or renderer.
- **No per-leaf buffer bloat:** Keep `packed::Leaf` word count and GPU leaf instance layout unchanged (zero new bytes per leaf).
- **Minimalist & fast:** Preserve existing performance ceilings (`bench:landscape`, `artifact-budgets.mjs`, `compile_size`).
- **Scope:** Core phenology + material shader math (`crates/telperion-core`, `crates/telperion-materials`, `crates/telperion-render`, `crates/telperion-ffi`), UE plugin `TelperionMaterialMath.ush` / FFI uniform sync if touched, preset regeneration (`yoshino-cherry.values` and autumn pigment parameters on existing deciduous presets where needed for realistic fall), and Studio playback wiring (`apps/studio/` if seasonal slider/year clock labels need alignment). Do NOT rewrite unrelated renderer subsystems or touch `/tmp/telperion-ue-*`.
- **No merge without explicit consent:** Open a Draft PR (or PR ready for review) with full visual proof; wait for operator approval before merging.

## Decision Context

- Operator diagnosed spiky green leaf clusters on Yoshino Cherry close-ups and flat/missing autumn transitions in the launch video (2026-12-20) and asked for a dedicated spec and immediate implementation before re-shooting the photoreal UE 5.9 walkthrough.
- Code audit verified all five root causes above directly in `material_math.wgsl`, `foliage.wgsl`, `yoshino-cherry.values`, `convert.rs`, `foliage_pack.rs`, and `mesh.rs`.
- Per project memory: build with `gpt-6.3-astra` (or Neon), skip dedicated security review for generator/shader PRs, and visually inspect default-age macro renders before presenting.

## Open Questions

- None blocking implementation: keep any new parameter names clean, continuous, and dormant at defaults, and ensure existing deciduous presets (`japanese-maple`, `oregon-white-oak`, `european-beech`, `silver-birch`, `weeping-willow`, `yoshino-cherry`) display botanically faithful autumn colour curves without altering their mature summer silhouettes beyond measured tolerances.

## Verification

[Seasonal proof and decisions](../../evidence/unified-botanical-phenology-and-staggered-leaf-phases/SUMMARY.md)
