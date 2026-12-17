---
id: multi-stem-shrub-root-crown-and-basal-renewal
title: Multi-stem shrub root crown and basal renewal
---

---
id: multi-stem-shrub-root-crown-and-basal-renewal
title: Multi-stem shrub root crown and basal renewal
---

## Goal

Let woody shrubs and coppiced/clumping multi-cane plants emerge as multiple independent upright woody shoots from a low ground-level root crown (lignotuber / stool) with true basal renewal — rather than converging through pipe-model thickening onto a single thick order-0 miniature-tree trunk stub at the soil line. Unlocks botanical shrub habits including Rosemary (*Salvia rosmarinus*), Lilac, Hazel, Rhododendron, Elderberry, Manzanita, and multi-cane woody shrubs.

Origin: Codex live MCP authoring audit of Rosemary (`.flow/prospects/rosemary-2026-12-17.md`, citing HortFlora & PROSEA).

## Architecture & Existing Codebase Analysis

Checked against `origin/master` (`85827cfc1`):
- `crates/telperion-core/src/pipeline/grow/propose.rs` (lines 130–145): Existing `/traits/form/basitony` (`0..=1`) reiterates basal shoots along the single order-0 collar segment (`t_lo = 0.04` to `t_hi = 0.50 - 0.14 * basitony`).
- `crates/telperion-core/src/pipeline/grow/basitony_tests.rs` (lines 405, 560–576): Basal exits intentionally attach above `root 0` on the single collar segment and preserve a tall order-0 trunk (`original_trunk_stays_tall_even_when_basal_sister_overtakes_is_main`).
- `crates/telperion-core/src/pipeline/grow/mechanics.rs` & `surface/`: Because every basal shoot enters the single order-0 collar above soil, pipe-model cross-sectional area sums all canes into one thick central trunk stub at `y = 0`, producing a miniature-tree trunk base even at `basitony = 1.0`.

## Proposed Continuous Parameter Surface

All parameters default `0`, dormant at `0`, zero species branches, zero artificial cane count caps:
- `/traits/form/basalStoolSpread` (`0..=1`, default `0`): Continuous spread of basal shoot emergence across a ground-level root crown / lignotuber instead of converging onto a single above-ground trunk collar, paired with continuous attenuation of single-stem order-0 dominance in favor of recurring basal cane renewal.
- (Exact parameter decomposition vs extending existing `basitony` coupling to be confirmed during design sign-off.)

## Acceptance Criteria

- **R1 — Continuous tree-to-shrub walk:** Sweep the basal stool parameter across `0, 0.1, 0.25, 0.5, 0.75, 1.0` with no discrete jump; at `1.0`, woody stems emerge cleanly from soil across a ground-level root crown with no thick single miniature-tree bole stub above soil.
- **R2 — Developmental growth & renewal:** Direct-age and year-by-year growth agree; new basal shoots reiterate from the crown over multiple years while older canes thicken independently without pipe-model inflation of a non-existent central bole.
- **R3 — Surface, wind & Hero/Forest parity:** Every basal cane seats cleanly into terrain (`<= 1 mm` CPU/Hero/Forest agreement), sways independently under wind with grounded collars, and renders cleanly across Hero, Forest, Wasm, and UE5.
- **R4 — Multi-species botanical proof:** 1024×1024 RTX 3080 PNGs across multiple seeds for Rosemary, Lilac/Hazel multi-cane shrub, and Rhododendron.
- **R5 — Dormancy & performance:** All shipped presets byte-identical at `0`; `<= 0%` dormant GPU change on Hero and Forest (RTX 3080 ABBA); Wasm under ceiling.

## Boundaries

- **In scope:** Ground-level multi-stem root-crown emergence, independent basal cane renewal and collar radii, terrain seating, wind grounding, and Hero/Forest/CPU/Wasm/UE5 parity.
- **Out of scope:** Clonal underground rhizome runners spanning metres between separate plants, species branches, or artificial stem limits.
