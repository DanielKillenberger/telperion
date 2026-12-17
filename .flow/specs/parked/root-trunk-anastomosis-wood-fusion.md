---
id: root-trunk-anastomosis-wood-fusion
title: Root & trunk anastomosis (wood fusion)
---

## Goal

Let living wood grow together. When roots, stems, or branches of the same tree remain in contact, their cambial growth can progressively unite them into a continuous woody junction, producing interconnected strangler fig lattices, welded banyan prop networks, naturally grafted surface roots, and joined stems with open windows, load-bearing connections, and continuous bark.

Prerequisite (not yet on master): `adventitious-aerial-roots` (PR #278).

## Botanical Scope

One continuous developmental response to sustained self-contact, dormant at zero, with zero species branches and zero artificial fusion limits:
- **Strangler fig:** Descending roots unite into an irregular, enclosing framework with visible openings and independently traceable axes.
- **Welded banyan:** Hanging roots, established props, and cross-connected supports form an open lattice beneath spreading limbs.
- **Natural root graft:** Surface roots meet, broaden, and unite while preserving collar and terrain relationships.
- **Joined stems:** Independently established stems develop a shared shoulder while retaining separate axes above the union.

## Architecture & Existing Codebase Analysis

Checked against `origin/master` (`50534dbc5`) and PR #278 (`ccfe91863`):
- `crates/telperion-core/src/tree.rs`: `Tree::nodes` enforces single-parent ancestry (`parent: Option<u32>`, validated strictly acyclic in `Tree::validate_range`) plus `roots: Vec<RootRun>`. Keep `Tree::nodes` acyclic for developmental ancestry; store sparse biological unions separately as persistent station-level contact/fusion records resolved before curve packing.
- `crates/telperion-core/src/pipeline/surface/curve.rs`, `surface/rings.rs`, `surface/curve/fillet.rs`, `surface/build.rs`: Shared wood surface builds closed tubular runs with parent-child fillets. Mature unions need a continuous shared exterior surface (no visibly intersecting twin cylinders) evaluated through the one private wood pipeline across CPU, Hero GPU (`curve_walk.wgsl`/`curve_emit.wgsl`), and Forest (`ForestCurveArena`, `forest_curve.wgsl`).
- `crates/telperion-core/src/wind/` (`rig.rs`, `wind.rs`, `damage.rs`): Motion rig uses parent-child hierarchy plus grounded prop pins. Fused closed loops need stable station-level mechanical coupling without immobilizing the crown or breaking cut/detachment isolation (`isolate_limbs`).
- Wasm / FFI / UE5: Preserve zero-fusion payload layouts, artifact ceilings (`scripts/artifact-budgets.json`), and live UE5 parity.

## Proposed Continuous Parameter Surface

Start with one continuous developmental parameter (add no outcome counters):
- `/traits/roots/anastomosis` (`0..=1`, default `0`): Rate at which sustained living wood contact consolidates into a shared structural junction. Dormant at `0`.

## Acceptance Criteria

- **R1 — Continuous developmental fusion:** Walk `anastomosis` across `0, 0.01, 0.1, 0.25, 0.5, 0.75, 1.0` with no discrete jump and no prescribed union count/spacing.
- **R2 — Developmental identity & repeatability:** Direct-age and retained year-by-year growth agree; contact identity survives resampling.
- **R3 — Continuous exterior:** Mature unions form a shared continuous bark exterior (<=1 mm CPU/Hero/Forest agreement; no hollow gaps or intersecting double tubes at grazing angles).
- **R4 — Mechanical connection:** Closed loops remain stable under wind impulses without freezing crown sway; cutting one limb updates union connectivity cleanly.
- **R5 — Multi-seed botanical proof:** Strangler fig, welded banyan, natural root graft, and joined stems across multiple seeds (1024x1024 RTX 3080 PNGs).
- **R6 — Dormancy & regression:** 11/11 shipped presets byte-identical at `anastomosis = 0`; <=0% dormant GPU change independently on Hero and Forest (RTX 3080 ABBA); Wasm under ceiling.

## Boundaries & Open Owner Decisions Before Build

- **In scope:** Self-grafting roots, stems, and branches of one tree; shared exterior junction geometry; wind coupling; Hero/Forest/CPU/Wasm/UE5 parity.
- **Out of scope:** Cross-tree grafting, hydraulic conducting-network simulation, new catalogue species presets, artificial fusion count limits.
- **Owner decisions before unparking:**
  1. Surface topology bar for complex multi-axis unions (locally manifold exterior vs blended collar).
  2. Whether fusion applies to all living wood (branch-to-branch too) or starts with roots/stems.
  3. Decay vs scar behavior when contact breaks before consolidation.
  4. Mechanical load-transfer bar beyond seam continuity under wind and cutting.
  5. Acceptable active GPU/memory envelope for dense strangler lattices.
