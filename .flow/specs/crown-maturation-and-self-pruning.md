---
id: crown-maturation-and-self-pruning
title: Age-dependent leader relaxation and unbounded height-relative self-pruning
---

# Age-dependent leader relaxation and unbounded height-relative self-pruning

## Context
The 5-species capability probe (`s-562`, 29 RTX 3080 tuning iterations across Weeping willow, Japanese maple, Baobab, Italian cypress, and Scots pine) exposed two high-leverage architectural limits in the botanical growth engine (`crates/telperion-core/src/pipeline/grow/`):

1. **Static apical dominance across age/height:** `Traits::vigor(pa, mc)` in `crates/telperion-core/src/pipeline/grow/traits.rs:317-325` holds `apical_control` constant over the entire life of the tree. Mature Scots pines, old broadleaves, and umbrella crowns cannot transition from strong juvenile vertical leader growth to a flattened, spreading mature crown without either stunting height or keeping a pointed central pole.
2. **Artificial 4.2 m self-pruning ceiling:** `Traits::clear_be_mult(z, h_tree, is_main)` in `crates/telperion-core/src/pipeline/grow/trait_curves.rs:116-126` clamps `let z_clear = (self.crown_clear_frac * h_tree).min(4.2);`. This fixed 4.2 m ceiling prevents tall mature conifers and broadleaves (12–25 m+) from clearing their lower bole proportionally to `crownClearFrac * h_tree`, violating the repository's "No artificial limits" policy.

## Requirements
- **R1 — Continuous crown-maturation leader relaxation (dormant at 0):**
  - Add continuous `/traits/form/*` parameter(s) (e.g., `apicalRelax` in `[0.0, 1.0]` and, if needed for smooth onset, a height-share threshold relative to `heightScale` or physiological maturation curve), default `0.0`, exposed through the catalogue, `docs/parameters.md`, and generated browser bindings.
  - When `apicalRelax == 0.0`, every growth step is **byte-identical** to base (zero change for all 8 shipped presets).
  - When `apicalRelax > 0.0`, effective apical control smoothly relaxes toward lateral parity as the tree approaches hydraulic maturity (e.g., as `h_tree / height_scale` rises), allowing juvenile trees to grow a clear upright leader while mature trees naturally flatten and broaden their upper crown into spreading/umbrella architecture — strictly inside the one growth cycle, zero species branches or fallbacks.
- **R2 — Unbounded height-relative lower-bole self-pruning:**
  - Remove the hardcoded `.min(4.2)` ceiling in `crates/telperion-core/src/pipeline/grow/trait_curves.rs:120` (and keep `clear_be_mult` dormant at `1.0` when `crown_clear_frac <= 0.0`).
  - Ensure all 8 shipped presets keep passing every existing calibration, height, crown-shape, and structural test without loosening assertions. If any existing preset's calibrated `crownClearFrac` relied implicitly on the 4.2 m cap at tall ages, verify whether recalibrating or adding a continuous, dormant-at-0 clearing-strength/profile parameter is cleaner while keeping tall high-`crownClearFrac` trees able to clear well above 4.2 m.
- **R3 — Verification & Proof:**
  - Core unit/integration tests proving:
    1. Byte-identical output at `apicalRelax == 0.0` for shipped presets (or documented parity if any preset changes only above 4.2 m).
    2. Continuous sweep of `apicalRelax` (`0.0 -> 0.5 -> 1.0`) on a mature tall conifer/broadleaf measurably increases crown width-to-height ratio / upper-lateral share while preserving juvenile leader growth at age 10.
    3. A tall mature tree (`h_tree > 12 m`) with high `crownClearFrac` (`0.6–0.8`) clears lower-bole branches significantly above 4.2 m compared to `crownClearFrac == 0.0`.
  - Regenerate `docs/parameters.md`, `src/browser/parameters.generated.ts`, and `docs/generation-limits-inventory.json` (if touched); pass both sub-second guards (`generation_limit_guard`, `compile_size`), Wasm/package budgets, cross-family review to `SHIP`, and CI.
  - Open an unmerged **Draft PR** (do NOT merge).

## Owned paths
- `crates/telperion-core/src/pipeline/grow/`
- `docs/parameters.md`, `src/browser/parameters.generated.ts` (regenerated)
- Tests under `crates/telperion-core/`

## Decision Context

Built on `feat/crown-maturation-and-self-pruning` from `4e2cec761`. Every number below was measured at seed 42 with `cargo test --profile ci -p telperion-core --lib crown_tests -- --nocapture` unless a line says otherwise.

- **R1 is one row, `/traits/form/apicalRelax` in `[0, 1]`, default 0.** Each year the grower reads its traits through `Traits::matured(h_tree)`, which moves `apical_control` the share `apicalRelax * smoothstep(0, heightScale, h_tree)` of the way to lateral parity (`lam_clamp_lo`, 0.05). Every reader of apical control in the year sees the same eased value: shoot vigor, the leader's tropism, the dominance term and the shared stem renewal. At 0 the product is exactly 0 and `lam - 0 * x` is `lam`, so the function needs no dormancy branch.
- **No onset row.** The spec allowed a height-share threshold "if needed for smooth onset". The smoothstep has zero slope at the seedling, and the measured ten-year-old leader does not move (spruce 2.798 m and birch 4.276 m at 0, 0.5 and 1), so the second row was not needed.
- **Relaxation trades mature height for spread.** At age 80 the spruce stands 28.07, 21.75 and 19.20 m at `apicalRelax` 0, 0.5 and 1, and the birch 22.97, 18.85 and 16.52 m. The mean foliage radius of the top third over the height rises 0.0572, 0.0841, 0.0897 for the spruce and 0.0784, 0.1087, 0.1216 for the birch. A throwaway run that relaxed shoot vigor alone still lost the height (spruce 21.9 m at 1), so the loss comes from the laterals' share of the carbon, as in a crown whose height growth culminates. A species that must keep its height raises `heightScale` with `apicalRelax`.
- **R2 removes the ceiling and adds no row.** `clear_be_mult` now clears below `crownClearFrac * h_tree` at any height. With `crownClearFrac` 0.7 the spruce (28.4 m) carries 15.1 m² of leaf on laterals between 4.2 and 8 m against 284.8 m² at 0, and the birch (23.1 m) 2.8 m² against 240.0 m². On `4e2cec761` the same spruce kept 266.3 m² of 284.8 m², so the new test is red on the base.
- **Which presets move.** A preset moves only in years when `crownClearFrac * h_tree` exceeds 4.2 m. The spruce and the date palm clear nothing (`crownClearFrac` 0). The ordinary tree, the oak, Telperion and Laurelin stay under 4.2 m through age 80. The birch (0.2) passes it above 21 m and the beech (0.26) above 16.15 m. `no_relaxation_grows_the_tree_it_grew_before` pins a digest of every segment for all eight presets, measured on `4e2cec761`, at age 80 (beech 60, birch 40), and they hold.
- **Parity above 4.2 m, no recalibration.** `broadleaf_and_synthetic_crowns` on the base and on the branch: the birch at 80 stands 23.076 m then 22.969 m, the beech at 80 16.683 m then 16.686 m, and the beech at 250 29.909 m then 29.688 m; the highest leafy primary moves by at most 0.155 m. Every existing height and crown assertion passes unchanged, so no preset's `crownClearFrac` was retuned and no clearing-strength row was added.
- **Review S1, declined: keep the two mature presets' bytes behind a clearing row whose default keeps 4.2 m.** Three round-1 reviewers read R1's "byte-identical" line as covering R2. R3.1 allows "documented parity if any preset changes only above 4.2 m", which is the case above, and R2 asks for the ceiling's removal. A row that keeps the old trees by default keeps the 4.2 m ceiling as that default, the artificial limit R2 and AGENTS.md "No artificial limits" remove. The owner can still ask for the bytes back; that is a retune of the birch's and the beech's `crownClearFrac`, outside this spec.
- **Re-pins the new row forces.** The four `catalogue_identity` digests read every family's text, which gains a field; the catalogue counts 460 rows, with `apicalRelax` on wire 459 after master's root, bark and petal-notch rows took 449–458; `sweep.rs` holds `/traits/form/apicalRelax` because no preset moves it; `docs/generation-limits-inventory.json` loses the `.min(4.2)` site. Studio's library reader defaults an absent `apicalRelax` to 0, as it does `limbLift`, so recipes published before the row still open.
- **Not run.** The `telperion-render` suites and the two `telperion-tune` picture tests need the GPU, which this build was told to leave to its siblings; the two picture tests were started once by mistake and refused at the device request ("Parent device is lost"). Studio was not opened live.

## Digest

`apicalRelax` eases a tree's apical control toward lateral parity as it nears `heightScale`, and `crownClearFrac` now clears to its share of any height.

| | Criterion | Proof |
|---|---|---|
| R1 | one continuous row, dormant at 0 | `no_relaxation_grows_the_tree_it_grew_before`: eight preset digests from `4e2cec761` |
| R1 | mature crown broadens, young leader kept | `relaxation_broadens_the_mature_crown_and_spares_the_young_leader` |
| R2 | no 4.2 m ceiling, dormant at 0 | `a_tall_tree_clears_its_bole_above_four_metres`, red on the base |
| R3 | references regenerated, guards and budgets pass | Decision Context |

Out of scope: retuning any preset, a species that uses the new row, renderer changes. No open questions.
