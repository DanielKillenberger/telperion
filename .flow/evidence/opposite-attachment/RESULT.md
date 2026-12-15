# Result: `opposite-attachment`

## Summary

Implemented the **Opposite & Decussate Leaf + Branch Attachment** botanical capability (`opposite-attachment`) in Telperion's continuous tree space without modifying any shipped `.values` preset, pin file, or renderer shader:

- Moved `"opposite-attachment"` from `capability::UNEXPRESSED` to `capability::EXPRESSED` (`crates/telperion-core/src/capability.rs`).
- Added `/traits/form/oppositeBranching` (`[0, 1]`, default `0.0`, wire `471`, `Site::Traits` rank `43`) to continuously transition structural lateral emission (`propose.rs`, `sinks.rs`, `arena.rs`) and meso-twig branching (`twigs.rs`) from alternate/spiral (`0.0`, bit-identical to `master`) to opposite-decussate paired shoots (`1.0`): paired laterals born at matching axial height (`Δs = 0`), `180°` opposite azimuth, and `90°` decussate twist between consecutive nodes (carrying mod-4 phase across multi-pair flushes and annual boundaries, fading competing planarity overrides smoothly to `0`, carrying unbiased lineage-keyed per-pair differential vigor asymmetry so mature broadleaf crowns grow organically rather than as cloned ladder rungs, and emerging twin laterals/secondary forks smoothly from zero length and recruitment on fixed-seed walks).
- Added `/canopy/oppositeLeaves` (`[0, 1]`, default `0.0`, wire `472`, `Site::Canopy` rank `17`) to continuously transition broadleaf composite shootlets (`spray.rs`, with exact quadrature area-conserving pair scales across all blade counts `k >= 2`), carried foliage packing (`foliage_pack.rs`), and station-based placement/planning (`station.rs`, `plan/stations.rs`, `plan.rs`, `placement.rs`, `prepared.rs`, uniformly across all `stations_per_internode` values and terminal clumps) from alternate/spiral (`0.0`, bit-identical to `master`) to `180°` opposite-decussate paired leaves (`1.0`) rotating `90°` at each successive station while conserving modeled optical leaf area (zero double-leaf explosion).
- Updated catalogue count (`471 -> 473`, after `origin/master` `aeef5cdd6` PR #244 wires `466–467` and PR #246 wires `468–470`), regenerated `docs/parameters.md`, `src/browser/parameters.generated.ts`, and `src/browser/presets.generated.ts`, refreshed `catalogue_identity.rs` digests, `suite::sweep::HELD`, and `suite::geometry_benchmark.rs`, and added frozen library entry hydration in `apps/studio/trees.ts` (`tests/public-library.test.ts`).

## Synthetic Visual Proof Specimens (RTX 3080, 1024×1024 WebGPU Studio)

- **Code commit:** `7b7f1fb03b96d60b91c5a625370108e14d78f279` (merged with `origin/master` `047db27e4`, including PR #240's organically curved woody twigs and PR #243)
- **Render timestamp (UTC):** `2026-12-15T12:13:52Z`
- **Capture command:**
  `flock /tmp/telperion-gpu.lock env VK_LOADER_LAYERS_DISABLE=~implicit~ cargo test --profile ci -p telperion-render --test opposite_attachment_gallery -- --ignored --nocapture`

All 22 full-resolution `1024×1024` PNGs saved under `/tmp/telperion-gallery/opposite-attachment/` and visually inspected (100% matched A/B cameras across `whole`, `bare`, `closeup_bare`, and `closeup_whole`; scale figure hidden on close-ups and orthogonal macros):

| Specimen | Variant | Curve Runs | Foliage Instances | Height | Visual Inspection |
|---|---|---:|---:|---:|---|
| Synthetic European Ash (age 35, seed 42) | `0.0` baseline | 16,989 | 57,401 | 7.42 m | Deciduous broadleaf dome with staggered alternate limbs & leaves |
| Synthetic European Ash (age 35, seed 42) | `1.0` opposite | 33,379 | 52,815 | 7.25 m | Ascending deciduous broadleaf dome with organic asymmetrical `180°` opposite / `90°` decussate scaffold pairs & opposite leaves reaching distal twig tips |
| Synthetic Sugar Maple (age 18, seed 7) | `0.0` baseline | 1,852 | 2,638 | 5.12 m | Ascending maple crown with staggered alternate branches & single palmate leaves |
| Synthetic Sugar Maple (age 18, seed 7) | `1.0` opposite | 3,428 | 2,502 | 4.95 m | Ascending maple crown with unmistakable `180°` opposite V-pairs, paired twigs, and opposite palmate leaf pairs clothing distal twig tips |
| Isolated Woody Shoot (age 9, seed 42, `0°` & `90°`) | `0.0` vs `1.0` | 143 vs 342 | 1,292 vs 1,634 | 4.64 vs 4.56 m | 4 consecutive shared trunk nodes cleanly inside frame alternating `0° <-> 90°` between orthogonal views |
| Isolated Leafy Shoot (age 2, seed 7, `0°` & `90°`) | `0.0` vs `1.0` | 18 vs 18 | 67 vs 67 | — (`0.96 m` twig) | Single isolated curved shoot with 4 unobstructed consecutive shared nodes, both opposite petioles clearly traceable alternating `180°` flat-in-plane <-> `90°` decussate across `0°` and `90°` views |

![Synthetic European Ash 0.0 vs 1.0 matched A/B comparison](ash-olive-comparison.jpg)
![Synthetic Sugar Maple 0.0 vs 1.0 matched A/B comparison](maple-dogwood-comparison.jpg)
![Orthogonal 0° and 90° isolated-shoot woody and leafy decussate macros](decussate-orthogonal-macros.jpg)

## Base vs Head 12-Preset Bit-Identity Proof (`0.0` Dormancy)

Verified byte-for-byte identity of `skeleton`, `element`, `wood`, `leaves`, `structure`, and `field` across all 12 shipped presets at `seed=7, age=12` comparing an isolated detached base worktree (`b1c115beb`) against `7b7f1fb03` via `artifact_digest <preset> 7 12 | sha256sum`:

| Preset | Base (`b1c115beb`) == Head SHA-256 |
|---|---|
| `ordinary` | `fc9fb4af180d42f023cf2b3b5abad9ca7ae09180fb422ddc815f38890290863a` |
| `oregon-white-oak` | `226bb79cc786415cb14b3eedfadce245d45db883d014d4484cceba998d1c8bb2` |
| `norway-spruce` | `cb3c4c268f8414668bef46d19fe5e3441185e13ac0a9e044434bb2e3075f6459` |
| `scots-pine` | `64c0b12d59c766608953585305995bbc2e9c66360cdcdfb0ea08d2116202f067` |
| `japanese-maple` | `31f034208dfe175c23ef94aa8daafc29fd8c8e5cab2131822b6bc2a914836145` |
| `european-beech` | `5f21af6d3d237d7c29f90b01fba902ae2a9d422409c4741b2057ea52f6e1aeb4` |
| `silver-birch` | `9e3d423a481d1180da45438b517ec9d8e3633d33c8796c642eac3d8a9ae18723` |
| `weeping-willow` | `5d66d510afc814bd87d920a01035c310acbe74beaabc577ebe8ab54e2f6beedd` |
| `date-palm` | `cf77420c23eb3bbb9838b72193e35ddc62673467c16a1de0f9666049e1dc2bc7` |
| `yoshino-cherry` | `5b0f9431eb2e625205dd1259d976d759f21b353ea2c6e9cbef070cc1cd9489be` |
| `telperion` | `54d6ce22ddfd986c6c1d5b589c68e875be6308ca402b01502177e73787f7cf26` |
| `laurelin` | `8b27eca5960a8dc829b3aabccca6ab1c88e5f0a395e9c2bd1cabb88f9c8c32c4` |

## Verification

- `cargo test --profile ci -p telperion-core --lib opposite_attachment_tests`: 15/15 passed (including joint `#244 + #246 + #245` coexistence, 12-preset dormancy, and joint `sprayFlatten` × `oppositeLeaves` station continuity)
- `cargo test --profile ci -p telperion-core --lib`: 681/681 passed (38 ignored; includes `scale_spray_tests` 14/14, `palmate_frond_tests` 21/21, `opposite_fork_threshold_tests` 1/1, `catalogue::tests` 10/10, `suite::geometry_benchmark` 4/4, `crown_tests` 6/6)
- `cargo test --profile ci -p telperion-core --test capability`: 11/11 passed
- `cargo test --profile ci -p telperion-core --test catalogue_identity`: 8/8 passed
- `cargo test --profile ci -p telperion-core --test generation_limit_guard`: 2/2 passed (0 unclassified sites)
- `cargo test --profile ci -p telperion-core --test parameter_reference`: 2/2 passed
- `cargo test --profile ci -p telperion-render --lib compile_size`: 2/2 passed
- `cargo test --profile ci -p telperion-core --no-default-features --lib`: 176/176 passed (6 ignored)
- `npm run build && node scripts/artifact-budgets.mjs`: passed (`dist/telperion.wasm` 1,177,387 / 1,338,000 B; `dist/presets.js` 139,520 / 200,000 B)
- `npx vitest run`: 54/54 files, 557/557 tests passed
- `npm run typecheck`: passed
- `cargo fmt --all --check`: passed
