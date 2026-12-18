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

## Continuous parameter surface

All parameters default `0`, dormant at `0`, zero species branches, zero artificial cane count caps:
- `/traits/form/basalStoolSpread` (`0..=1`, default `0`): Continuous spread of basal shoot emergence across a ground-level root crown / lignotuber instead of converging onto a single above-ground trunk collar, paired with continuous attenuation of single-stem order-0 dominance in favor of recurring basal cane renewal.


## Acceptance Criteria

- **R1 — Continuous tree-to-shrub walk:** Sweep the basal stool parameter across `0, 0.1, 0.25, 0.5, 0.75, 1.0` with no discrete jump; at `1.0`, woody stems emerge cleanly from soil across a ground-level root crown with no thick single miniature-tree bole stub above soil.
- **R2 — Developmental growth & renewal:** Direct-age and year-by-year growth agree; new basal shoots reiterate from the crown over multiple years while older canes thicken independently without pipe-model inflation of a non-existent central bole.
- **R3 — Surface, wind & Hero/Forest parity:** Every basal cane seats cleanly into terrain (`<= 1 mm` CPU/Hero/Forest agreement), sways independently under wind with grounded collars, and renders cleanly across Hero, Forest, Wasm, and UE5.
- **R4 — Multi-species botanical proof:** 1024×1024 RTX 3080 PNGs across multiple seeds for Rosemary, Lilac/Hazel multi-cane shrub, and Rhododendron.
- **R5 — Dormancy & performance:** All shipped presets byte-identical at `0`; `<= 0%` dormant GPU change on Hero and Forest (RTX 3080 ABBA); Wasm under ceiling.

## Boundaries

- **In scope:** Ground-level multi-stem root-crown emergence, independent basal cane renewal and collar radii, terrain seating, wind grounding, and Hero/Forest/CPU/Wasm/UE5 parity.
- **Out of scope:** Clonal underground rhizome runners spanning metres between separate plants, species branches, or artificial stem limits.

## Decision Context

On 18 Dec 2026 the host confirmed wire 430 and kept basitony as the release and identity parameter. The new parameter transfers support to the soil as existing crown buds renew. Keyed direction, radius and competition vary by seed. The first half of the walk lowers insertion to the soil, the second spreads those buds across it. No second grower, count limit or species switch. The host approved local height callbacks on the core build, flat live captures and no renderer terrain simulation or automatic resampling of prebuilt meshes.

Daniel selected Main Codex Astra 6.3 high for the build and Piniburger Gemini 4 Neon high for review. The draft stays unmerged pending independent visual QA. See the [measurements and images](../evidence/multi-stem-shrub-root-crown-and-basal-renewal/RESULT.md).

## Verification

The six-step growth, local grade, wind, engine captures, renewal and dormant byte checks passed. The two Hero ABBA comparisons measured +0.220% and +0.370%. Both exceed the zero threshold. Forest measured −0.290% and −0.325%. The host accepted this difference for a draft on 18 Dec 2026, with both measurements disclosed and independent visual QA still required. Piniburger returned SHIP on c1a523d06 with no open findings. See the results for the seven local renderer failures also observed on two baseline checkouts.

## Digest

R1–R2 cover the six-step walk, annual replay and independent support. R3 covers terrain, rendering and motion. R4 checks three shrub habits across seeds. R5 requires dormant equality and unchanged budgets. Underground runners and additional presets remain outside scope.

## Friction

- The shell guard refused dynamic output redirects during setup and a test edit. Literal evidence and source paths worked.
- The generation inventory caught two false positives during development and one stale absolute wood-bud height entry after the slope fix. The implementation iterates over matrix rows, preserves the existing numeric floor and retires the obsolete literal site.
- The session browser lacked WebGPU. Headless Chromium with the landscape Vulkan flags reached the RTX adapter. This is a local setup issue.
- Nextest discovery obscured the occupancy example error. Listing separately identified the private accessor, now public for the audit. Retaining stderr in gate discovery would avoid the extra step.
- Contended GPU samples cost whole timing blocks. Use a quiet window and reject only complete invalid blocks. Queue admission once changed between the check and launch. The capture wrapper now refuses a wait immediately under the outer lock.
- The baseline archive needed the Studio scenario data as a compile-time input. Include it in focused renderer archives.
- Two exact catalogue checks lagged the generated table. Both now assert the new counts. Include catalogue tests in wire verification.
- One contracts review stalled on reading Git metadata. The replacement read the prepared diff and source directly.
- Duplicate terrain solver instantiations put an intermediate Wasm build 951 bytes over budget. One level root plate layout and a shared terrain lookup removed the duplicate.
- PR #285 changed a Forest packer signature on master. The first hosted renderer job failed after two minutes. The slope test now calls the detailed production packer common to both revisions. Verify helper signatures on the merge candidate as well as the branch.
- The second hosted renderer job found a stale expectation for the parentless fine stem after three minutes. The focused sapling directory checks now include the new terminal bud and preserve exact buffer comparisons.
