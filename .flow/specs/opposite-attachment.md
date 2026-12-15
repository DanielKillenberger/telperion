---
id: opposite-attachment
title: Opposite and decussate leaf and branch attachment
---

# Opposite and decussate leaf and branch attachment

## Context

`crates/telperion-core/src/capability.rs` has listed `"opposite-attachment"` in `UNEXPRESSED` as the remaining architectural gap for opposite-decussate broadleaf taxa (such as European Ash *Fraxinus excelsior*, Olive *Olea europaea*, Sugar Maple *Acer saccharum*, and Dogwood *Cornus*). Previously, structural lateral emission (`propose.rs`), primary meso-twigs (`twigs.rs`), composite broadleaf shootlets (`spray.rs`), carried foliage packing (`foliage_pack.rs`), and station-based foliage placement (`station.rs`, `plan/stations.rs`) all emitted alternate/spiral attachments one to a node.

## Requirements

- **R1 — `/traits/form/oppositeBranching` (continuous, `share`, `Bounds::closed(0.0, 1.0)`, default `0.0`, wire `471`):**
  - Continuously transitions structural lateral emission (`propose.rs`, `sinks.rs`, `arena.rs`) and meso-twig branching (`twigs.rs`) from alternate/spiral (`0.0`, bit-identical to `master`) to opposite-decussate paired laterals (`1.0`): two lateral shoots born symmetrically `180°` apart at matching axial height (`Δs ≈ 0`) with `90°` decussate twist between successive nodes along the parent axis (both intra-flush and across multi-pair annual flushes, even under nonzero planarity).
  - Continuity by construction: as `oppositeBranching` rises from `0.0` to `1.0` on a fixed seed, twin laterals emerge smoothly from vanishing initial length and recruitment keyed to lineage, with zero discrete switch or pop.
- **R2 — `/canopy/oppositeLeaves` (continuous, `share`, `Bounds::closed(0.0, 1.0)`, default `0.0`, wire `472`):**
  - Continuously transitions leaf placement along leaf-bearing shoots (`pipeline/grow/spray.rs`, `pipeline/grow/foliage_pack.rs`, `pipeline/foliage/station.rs`, `pipeline/foliage/plan/stations.rs`, `pipeline/foliage/plan.rs`, `pipeline/foliage/prepared.rs`) from alternate/spiral (`0.0`, bit-identical to `master`) to opposite-decussate leaf pairs (`1.0`): paired leaves attached `180°` apart at each station, rotating `90°` at each successive station, while conserving modeled optical leaf area (no double-leaf explosion).
- **R3 — Capability, Catalogue, Blending & Hydration:**
  - Move `"opposite-attachment"` from `capability::UNEXPRESSED` to `capability::EXPRESSED`.
  - Catalogue count rises `471 -> 473` (contiguous wires `0..473`); regenerate `docs/parameters.md`, `src/browser/parameters.generated.ts`, and `src/browser/presets.generated.ts`; refresh `catalogue_identity.rs` digests and `suite::sweep::HELD`.
  - Keep all 12 shipped `.values` presets and pin files completely untouched and bit-identical at default `0.0`.
  - Ensure `blend::families` and `blend::centroid` handle both parameters linearly and permutation-invariantly, and hydrate frozen Studio library entries missing the new rows in `apps/studio/trees.ts` (covered by `tests/public-library.test.ts`).
- **R4 — Proof Tests & RTX 3080 Visual QA Stills:**
  - Comprehensive unit, geometry, optical-area-conservation, dormancy, blending, capability, and continuous-walk tests in `crates/telperion-core/src/pipeline/grow/opposite_attachment_tests.rs`.
  - In-memory synthetic proof specimens (untouched shipped `.values` presets):
    1. Synthetic European Ash / Olive (age 35–40) at `0.0` baseline vs `1.0` opposite.
    2. Synthetic Sugar Maple / Dogwood close-up twig & leaf spray at `0.0` baseline vs `1.0` opposite.
  - Full-resolution `1024×1024` RTX 3080 WebGPU Studio stills (`whole`, `bare`, `closeup_bare`, `closeup_whole` — both `0.0` and `1.0`) saved to `/tmp/telperion-gallery/opposite-attachment/`, visually inspected, and summarized with compact comparison contact-sheet JPGs in `.flow/evidence/opposite-attachment/RESULT.md`.

## Owned Paths

- `crates/telperion-core/src/capability.rs`, `crates/telperion-core/tests/capability.rs`
- `crates/telperion-core/src/pipeline/grow/{arena.rs,traits_form.rs,traits.rs,propose.rs,sinks.rs,twigs.rs,spray.rs,foliage_pack.rs,mod.rs,opposite_attachment_tests.rs}`
- `crates/telperion-core/src/pipeline/{stage.rs,drawn.rs}`
- `crates/telperion-core/src/pipeline/foliage/{canopy/params.rs,plan/stations.rs,plan.rs,placement.rs,prepared.rs,station.rs}`
- `crates/telperion-core/src/catalogue/tests.rs`, `crates/telperion-core/src/suite/sweep.rs`, `crates/telperion-core/tests/catalogue_identity.rs`
- `crates/telperion-render/tests/opposite_attachment_gallery.rs`
- `docs/parameters.md`, `src/browser/parameters.generated.ts`, `src/browser/presets.generated.ts`
- `apps/studio/trees.ts`, `tests/public-library.test.ts`
- `.flow/specs/opposite-attachment.md`, `.flow/evidence/opposite-attachment/`

## Decision Context

Built on `feat/opposite-attachment` and merged onto `origin/master` (`aeef5cdd6`, after PR #244 `scale-conifer-sprays` wires `466–467`, PR #246 `palmate-compound-and-fan-fronds` wires `468–470`, and PR #248).

- **Wire and check ranks:** Highest existing wire on `origin/master` (`aeef5cdd6`) is `470`. `/traits/form/oppositeBranching` appends at wire `471` (`Site::Traits` rank `43`, `=> [Grow]`), and `/canopy/oppositeLeaves` appends at wire `472` (`Site::Canopy` rank `17`, `=> [Plan, Expand]`), bringing the catalogue to `473` rows (`0..473`).
- **Capability derivation (`DERIVABLE`):** `capability::DERIVABLE` holds the 13 names produced across the shipped presets (`crates/telperion-core/tests/capability.rs` asserts exact equality between `DERIVABLE` and the union of `derived(preset)` over shipped presets). Because no shipped `.values` preset is edited, `"opposite-attachment"` moves from `UNEXPRESSED` to `EXPRESSED` without altering `DERIVABLE`.
- **Decussate phase persistence (`arena.rs`, `propose.rs`):** Two spare bits in `Segment::flags` (`FLAG_DECUSSATE_MASK`, `0` at default `oppositeBranching == 0.0`) carry the mod-4 quarter-turn phase along each continuing axis without widening `Segment`, ensuring consecutive opposite lateral pairs rotate by `90°` across multi-pair flushes and annual boundaries while fading competing planarity overrides smoothly to `0` at `oppositeBranching == 1.0`.
- **Optical leaf area conservation without double-leaf explosion:** Composite shootlets (`spray.rs`) blend each opposite pair's blade scale in area-preserving quadrature so total optical leaf area is conserved across every blade count `k >= 2` and every `oppositeLeaves in [0, 1]`. Both `place_carried_sprays` (`foliage_pack.rs`) and station placement/planning (`station.rs`, `plan/stations.rs`, `plan.rs`) preserve exact instance/station counts by pairing consecutive slots `(2p, 2p + 1)` smoothly onto shared axial stations at `180°` opposite azimuths with `90°` decussate twist across all `stations_per_internode` values and terminal clumps.
- **Prepared GPU station fallback (`prepared.rs`):** `supports_stations` returns `false` when `opposite_leaves > 0.0`, cleanly routing non-carried opposite-leaf placement through CPU `station.rs` while leaving `opposite_leaves == 0.0` bit-identical.

## Digest

| | Criterion | Proof |
|---|---|---|
| R1 | `/traits/form/oppositeBranching` `[0, 1]`, dormant at 0, smooth twin emergence, `180°` pairs + `90°` decussate | `opposite_attachment_tests` (geometry + continuous walk + dormancy) |
| R2 | `/canopy/oppositeLeaves` `[0, 1]`, dormant at 0, `180°` pairs + `90°` decussate, optical area conserved | `opposite_attachment_tests` (carried single-leaf, composite spray, and station paths) |
| R3 | `capability::EXPRESSED`, wires `471–472`, regenerated docs/TS, permutation-invariant blending, Studio hydration | `capability`, `catalogue::tests`, `parameter_reference`, `catalogue_identity`, `public-library.test.ts` |
| R4 | 12-preset bit-identity, RTX 3080 `1024×1024` Studio stills (`whole`, `bare`, `closeup_bare`, `closeup_whole`) | `crown_tests`, `suite::catalogue::pins`, `RESULT.md` contact sheets |

Out of scope: editing shipped `.values` presets or pin files, renderer shader changes, merging PR. No open questions.
