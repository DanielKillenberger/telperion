---
id: umbellate-crown-release
title: Determinate Umbellate and Flat-Topped Crown Release
after: studio-decoupled-growth-fps
---

## Goal

Enable authentic determinate umbellate, candelabra, and flat-topped tabular crowns (Hallé & Oldeman *Leeuwenberg / Aubréville* crown arrest) atop tall clear or parenchyma-swollen trunks — unlocking Madagascar & African Baobabs (*Adansonia grandidieri*), African Umbrella Acacias (*Vachellia tortilis*), Italian Stone Pines (*Pinus pinea*), mature Scots Pines (*Pinus sylvestris*), Cedars of Lebanon (*Cedrus libani*), and Royal Poincianas (*Delonix regia*) across Telperion's continuous tree space with zero species branches — through a single continuous, dormant-at-zero developmental trait: **`/traits/form/crownArrest`** (wire `401`).

Observed defect in live Astra 6.3 rehearsal on `master` (`98fd21bf0`):
- Authoring *Adansonia grandidieri* with `/traits/wood/storageParenchyma` + `/traits/wood/storageFocus` produced a massive swollen bottle column cleanly.
- Keeping the trunk straight and unbranched up to 14–18 m required high `apicalControl` (`0.80–0.95`). Above `apicalRelaxHeightM`, `apicalRelax` softened `apicalControl` gradually from `z = 0`, while the central leader (`order == 0`) kept steering straight up (`u_trop = [0, 0, 1]`, `sag.rs` reaction-wood straightening) and elongating past the release height as a pointed conifer-like spire, while `dominance` lateral reach-clipping (`pass2.rs`) and `whorl`/low-vigor lateral buds left thin spaced side shoots instead of a stout, radiating flat-topped summit candelabra.

## Botanical Checks (`STRATEGY.md`, "Botanical causes, not sculpted outcomes")

1. **Developmental causes, never sculpted outcomes:** `/traits/form/crownArrest` models determinate terminal-meristem arrest, acrotonic sub-apical bud release, and upper-crown plagiotropic flattening coupled to existing `apicalRelaxHeightM` (falling back to `heightScale` when zero). Zero species branches, zero arm-count knobs, zero canopy-box cuts, and zero post-hoc mesh warps.
2. **Generalize existing organs before adding new mechanisms:** Uses the existing apical-control maturation (`matured`), sympodial relay fork + golden-angle lateral bud pool (`sinks.rs`, `propose.rs`), plagiotropic pitch/planarity steering (`propose.rs`), hydraulic/reach extension damping (`pass2.rs`), reaction-wood / limb-lift biomechanics (`sag.rs`), and pipe + mechanical + cambial-parenchyma section solver (`mechanics.rs`). Adds zero bytes to `Segment` (`136 B`), `SinkCandidate` (`120 B`), or `CommittedNewSeg` (`152 B`), and zero new side tables on `Arena`.
3. **Species are propensities, not blueprints:** Across seeds, summit arm count, exact fork heights, azimuths, relative bough thicknesses, and crown-release height (`±8%` genotype vigor modulation dormant at `crownArrest == 0`) diverge organically via keyed bud draws and Beer-Lambert light competition, while fixed-seed parameter walks remain strictly continuous.

## Acceptance Criteria

- **R1 — Single causal row (wire 401, 402 total rows):** Add `/traits/form/crownArrest` (`"share"`, `Bounds::closed(0.0, 1.0)`, default `0.0`, `Blend::Linear`, `Stage::Grow`) on wire `401` in `FormTraits` (`traits_form.rs`, `traits.rs`) with rich botanical `meaning` text covering flat-topped, umbrella, tabular, and candelabra crown arrest at release height (`apicalRelaxHeightM` or `heightScale`). Total catalogue rows become `402` (`0..=401`, after `retire-80-dead-legacy-rows` compacted wires to `0..=400`). No shipped `.values` preset is edited.
- **R2 — 100% dormant at zero & zero struct growth:** When `crownArrest == 0.0` (and `storageParenchyma == 0.0`), all 12 shipped presets and all non-parenchyma trees grow and surface bit-for-bit identically to `origin/master` (`98fd21bf0`, zero digest regressions, zero runtime overhead). `size_of::<Segment>() == 136`, `size_of::<SinkCandidate>() == 120`, and `size_of::<CommittedNewSeg>() == 152` hold (`compile_size` and `generation_limit_guard` green).
- **R3 — Determinate leader arrest & stout summit candelabra redistribution (`trait_curves.rs`, `sinks.rs`, `propose.rs`, `sag.rs`):** When `crownArrest > 0.0`, smoothly coupled to `release_height_m()` (`apical_relax_height_m` when `> 0`, else `height_scale`, with zero artificial metre floor) via smooth arrest intensity `ca_eff = crownArrest²` (so quarter-walk progression `0.00 -> 0.25 -> 0.50 -> 0.75 -> 1.00` distributes flattening evenly without front-loading Q1 while reaching full `1.0` at `crownArrest == 1.0`):
  - Below the release band (`z < 0.72 * H_r`), the trunk preserves full `apicalControl` (blending any legacy `apicalRelax` smoothly toward the delayed release schedule by `(1 - ca_eff)`) so tall clear or parenchyma-swollen boles ascend cleanly without premature mid-trunk collapse.
  - As tree height enters the apical-release band (`0.72 * H_r -> 0.96 * H_r`), `matured()` smoothly relaxes `apical_control` toward lateral parity by `ca_eff`, unclipping `dominance` reach on summit boughs (`pass2.rs`) and restoring lateral vigor before terminal leader arrest locks in.
  - On stem tips (`order == 0` and reiterated basal trunks with `reit > 0`) inside the summit release band (`0.78 * H_r -> 1.02 * H_r`), terminal arrest smoothly induces wrap-free phyllotactic sympodial candelabra forking (flaring to wide symmetric terminal Y-forks at the summit ceiling) and releases vigorous acrotonic sub-apical primary boughs (relaxed `(1 - share)` suppression and low codominant PA blended toward `s.pa + relay_pa_frac * pa_step_eff`) while releasing `order == 0` orthotropic vertical steering and reaction-wood vertical straightening (`sag.rs`) so the central leader merges into the radiating summit boughs instead of poking up as a central spire.
- **R4 — Tabular / umbrella ceiling flattening (`trait_curves.rs`, `pass2.rs`, `propose.rs`, `sag.rs`):** Above the summit fork (`(0.98 + 0.35 * (1 - crownArrest)²) * H_r -> H_ceil`, where `H_ceil = H_r * (1.20 + 1.15 * (1 - crownArrest)²)` descends smoothly from high above to `1.20 * H_r` at full arrest), `crown_ceiling_at(z)` smoothly:
  - Flattens positive target shoot pitch toward horizontal (with gentle downward bow on overshoot above `0.96 * H_ceil`), boosts restoring tropism near the ceiling, damps positive upward phototropic pull (`g_perp[2] > 0`) while preserving horizontal radial light-seeking and gap-filling, and releases conifer `ortho_eff` relay verticality so summit arms spread outward.
  - Fans upper-crown lateral branching smoothly toward horizontal flank planarity and flattens upward-inserted lateral vectors near the ceiling scaled continuously by `(1 - oppositeBranching)` so opposite-decussate 180° pairing and 90° quarter-turn geometry remain exact at `oppositeBranching == 1.0`.
  - Smoothly damps vertical elongation in `tip_g()` (`pass2.rs`) by `ca_eff` on upward-pointing tips above `0.88 * H_ceil` and stem tips above `(1.02 + 0.85 * (1 - crownArrest)²) * H_r` (affecting flush length only, never gross assimilation) while allowing horizontal shoots at ceiling height to keep expanding the umbrella crown laterally.
  - Flattens `sag.rs` limb-lift elevation goal near the ceiling so biomechanical recovery never bends arrested umbrella limbs back up through the flat roof.
  - Once the summit umbrella establishes (`0.92 * H_r -> 1.12 * H_r`), sharpens lower-bole self-pruning below `crownClearFrac * h_tree` by `ca_eff` using trunk-exit `fork_z` (propagated with continuous basal-reiteration awareness so secondary reiterated trunks retain their own summit crowns while clearing their lower boles, and low-`crownClearFrac` cedars retain all lower horizontal tiers).
- **R5 — Organic junction taper, thick-stem surface continuity, multi-trait compatibility & across-seed diversity:**
  - Combined with `storageParenchyma > 0` (e.g. Madagascar Baobab), stout summit candelabra boughs share crown water flux and maintain 100% monotonic stem-to-bough radius and parenchyma-swell taper (`parenchyma_tests.rs` invariant holds with zero abrupt necking) and exact carbon conservation (`max_eps_flow < 1e-9`, `max_eps_stock < 1e-9`).
  - On cambial parenchyma-swollen stems (`root_wood_radius > 0`, scale-invariant `parenchyma_swell_weight(tree)` smoothly ramping over `r0 / r_wood ∈ [1.02, 1.50]`, strictly `0.0` whenever `storageParenchyma == 0.0`), `pipeline/surface/` (`stool.rs`, `samples.rs`) smooths sub-diameter juvenile centerline jogs and axial radius-slope corners (preventing `R · Δθ >= Δs` ring self-folding and dark circumferential bands), aligns child sockets to their parent's smoothed centerline, attenuates harsh woody `relief()` elbow kinks by `(1 - pw)`, respects authored `forkSocket` and `socketContainment` bounds (including `0.0`), and enforces monotonic branch-exit collar taper (`samples[1].r <= samples[0].r` blended by `pw`) through smoothing so thick fleshy limbs never form bulbous protruding cap lips.
  - Compatible with `crownClearFrac` / `crownClearStrength` (clean clear boles on Baobab, Acacia, and Stone Pine; preserved lower horizontal tiers on Cedar of Lebanon where `crownClearFrac` is low), `basitony > 0` (multi-stem umbrella crowns), and across-seed genotype/developmental diversity (`N >= 4` distinct fork counts, arm heights, azimuths, and silhouettes).
  - Smooth monotonic progression across `crownArrest ∈ {0.00, 0.12, 0.25, 0.50, 0.62, 0.75, 1.00}` on a fixed seed, with first-quarter (`0.00 -> 0.25`) height reduction `< 45%` of total arrest drop.
- **R6 — Full-stack wiring, unit tests & guards:**
  - Wire `/traits/form/crownArrest` across catalogue, `capability` (`umbellate-crown-release`), `suite/sweep.rs`, `catalogue_identity.rs`, `docs/parameters.md`, `src/browser/parameters.generated.ts`, `src/browser/presets.generated.ts`, `apps/studio/trees.ts`, `tests/public-library.test.ts`, and `docs/generation-limits-inventory.json`.
  - Add comprehensive `umbellate_tests.rs` and `fork_tests.rs` coverage for all 12 dormant presets, continuity & proportional monotonic crown-top flattening (`0.0 -> 1.0`), intermediate `crown_arrest_eff` / `crown_ceiling_m` / `matured` contracts, `storageParenchyma > 0` monotonic taper + fold-free/non-bulbous/aligned sockets + authored socket-control respect, `basitony > 0` compatibility, across-seed diversity (`N >= 4`), wire round-trip, and blend interpolation.
  - Verify `generation_limit_guard`, `compile_size`, `socket_cavity`, `umbellate` + `parenchyma_tests` + `basitony_tests` + `crown_tests` + `across_seed_diversity_tests` + `pipeline::surface`, `telperion-core --no-default-features --lib`, `cargo fmt --all --check`, `npm run build && node scripts/artifact-budgets.mjs`, `npm run typecheck && npm test && npm run site:build`.
- **R7 — RTX 3080 Visual Proof Gallery & Astra 6.3 Cross-Family Review:**
  - Render `1024×1024` hardware RTX 3080 PNGs covering Madagascar Baobab (4 seeds, whole + bare + summit close-up), African Umbrella Acacia (4 seeds, whole + bare), Italian Stone Pine (4 seeds, whole + bare), Cedar of Lebanon (4 seeds, whole + bare), and continuous 7-step `crownArrest` walk (`0.00, 0.12, 0.25, 0.50, 0.62, 0.75, 1.00`, whole + bare) plus walk strips and contact sheets.
  - Inspect every rendered PNG directly before review and re-render fresh post-`SHIP` PNGs into `.flow/evidence/umbellate-crown-release/raw/` (gitignored) with compact contact sheets and `RESULT.md` in `.flow/evidence/umbellate-crown-release/`.
  - Pass cross-family code & security review on Main Codex (`gpt-6.3-astra`) with `<verdict>SHIP</verdict>` and zero open blocking findings.
  - Open an unmerged Draft PR against `master` following `docs/pr-format.md` and wait for 14/14 GitHub Actions CI checks green.

## Boundaries

- **Out of scope:** Edits to any shipped `.values` preset, renderer shader changes, `Segment` / `SinkCandidate` / `CommittedNewSeg` struct widening, branch-count or crown-box geometric override knobs, merging the PR.
- **No artificial limits:** No hard branch-count cap or hard year cutoff on summit forking; natural apical arrest, light competition, and hydraulic/carbon balance govern mature crown form.

## Decision Context

- **Coupled to `apicalRelaxHeightM` (fallback `heightScale`):** Reuses the existing release-height parameter (`release_height_m()`) so authors do not juggle two competing height thresholds, and `crownArrest` works seamlessly whether `apicalRelax` is `0.0` or `> 0.0`.
- **Zero side-table overhead:** Unlike `storageParenchyma` (`Arena::storage`) or `basitony` (`Arena::reiter`), determinate crown arrest is purely a function of segment height, heading, order, reiteration, and `Traits` — requiring zero extra `Arena` state and zero extra per-segment bytes.

## Open Questions

None.

## Digest

- Thesis: `/traits/form/crownArrest` (wire 401) couples determinate summit leader arrest, acrotonic candelabra bud release, and upper-canopy plagiotropic flattening to `apicalRelaxHeightM` (fallback `heightScale`), strictly dormant at `0.0`.

| | Criterion | Proof |
|---|---|---|
| R1, R6 | wire 401, 402 rows, full-stack wiring & checks | `catalogue::tests`, `catalogue_identity`, `capability`, `parameter_reference`, `public-library.test.ts`, `npm run build` + `artifact-budgets`, `typecheck`, `npm test`, `site:build` |
| R2 | bit-identical dormancy on 12 presets, struct sizes unchanged | `umbellate_tests`, `crown_tests`, `compile_size`, `generation_limit_guard` |
| R3, R4 | leader arrest, summit candelabra, tabular/umbrella flattening | `umbellate_tests` (walk `0.0..1.0`, spire absence, flatness, aspect ratio) |
| R5 | parenchyma monotonic taper, basitony, clearing, seed diversity | `umbellate_tests`, `parenchyma_tests`, `basitony_tests`, `across_seed_diversity_tests` |
| R7 | RTX 3080 1024×1024 gallery + `gpt-6.3-astra` `SHIP` + Draft PR 14/14 CI | `.flow/evidence/umbellate-crown-release/RESULT.md` + `raw/` PNGs |

In: grower (`trait_curves`, `engine`, `pass2`, `sinks`, `propose`, `sag`, `traits*`), catalogue/capability/sweep/Studio/generated tables, tests, RTX 3080 gallery. Out: shipped `.values` presets, renderer shaders, merging.
