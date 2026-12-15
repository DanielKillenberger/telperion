# Result: `opposite-attachment`

## Summary

Implemented the **Opposite & Decussate Leaf + Branch Attachment** botanical capability (`opposite-attachment`) in Telperion's continuous tree space without modifying any shipped `.values` preset, pin file, or renderer shader:

- Moved `"opposite-attachment"` from `capability::UNEXPRESSED` to `capability::EXPRESSED` (`crates/telperion-core/src/capability.rs`).
- Added `/traits/form/oppositeBranching` (`[0, 1]`, default `0.0`, wire `466`, `Site::Traits` rank `43`) to continuously transition structural lateral emission (`propose.rs`, `sinks.rs`, `arena.rs`) and meso-twig branching (`twigs.rs`) from alternate/spiral (`0.0`, bit-identical to `master`) to opposite-decussate paired shoots (`1.0`): paired laterals at matching axial height (`Δs = 0`), `180°` opposite azimuth, and `90°` decussate twist between consecutive nodes (carrying mod-4 phase across multi-pair flushes and annual boundaries, fading competing planarity overrides smoothly to `0`, and emerging twin laterals/secondary forks smoothly from zero length and recruitment on fixed-seed walks).
- Added `/canopy/oppositeLeaves` (`[0, 1]`, default `0.0`, wire `467`, `Site::Canopy` rank `16`) to continuously transition broadleaf composite shootlets (`spray.rs`, with exact quadrature area-conserving pair scales across all blade counts `k >= 2`), carried foliage packing (`foliage_pack.rs`), and station-based placement/planning (`station.rs`, `plan/stations.rs`, `plan.rs`, `placement.rs`, `prepared.rs`, uniformly across all `stations_per_internode` values and terminal clumps) from alternate/spiral (`0.0`, bit-identical to `master`) to `180°` opposite-decussate paired leaves (`1.0`) rotating `90°` at each successive station while conserving modeled optical leaf area (zero double-leaf explosion).
- Updated catalogue count (`466 -> 468`), regenerated `docs/parameters.md`, `src/browser/parameters.generated.ts`, and `src/browser/presets.generated.ts`, refreshed `catalogue_identity.rs` digests and `suite::sweep::HELD`, and added frozen library entry hydration in `apps/studio/trees.ts` (`tests/public-library.test.ts`).

## Synthetic Visual Proof Specimens (RTX 3080, 1024×1024 WebGPU Studio)

Captured via:
`flock /tmp/telperion-gpu.lock env VK_LOADER_LAYERS_DISABLE=~implicit~ cargo test --profile ci -p telperion-render --test opposite_attachment_gallery -- --ignored --nocapture`

Full-resolution `1024×1024` PNGs saved under `/tmp/telperion-gallery/opposite-attachment/` and visually inspected:

| Specimen | Variant | Curve Runs | Foliage Instances | Height | Visual Inspection |
|---|---|---:|---:|---:|---|
| Synthetic European Ash / Olive (age 36, seed 42) | `0.0` baseline | 8,348 | 17,383 | 9.56 m | Alternate staggered limbs & single leaves |
| Synthetic European Ash / Olive (age 36, seed 42) | `1.0` opposite | 22,575 | 16,768 | 7.97 m | Unmistakable `180°` opposite scaffold & twig pairs, `90°` decussate cross, opposite paired leaves |
| Synthetic Sugar Maple / Dogwood (age 18, seed 7) | `0.0` baseline | 2,056 | 3,182 | 4.73 m | Alternate staggered branches & single palmate leaves |
| Synthetic Sugar Maple / Dogwood (age 18, seed 7) | `1.0` opposite | 4,606 | 3,034 | 4.35 m | Unmistakable `180°` opposite branch/twig forks & paired palmate leaves with conserved leaf count |

![Synthetic European Ash / Olive 0.0 vs 1.0 comparison](ash-olive-comparison.jpg)
![Synthetic Sugar Maple / Dogwood 0.0 vs 1.0 comparison](maple-dogwood-comparison.jpg)

## Base vs Head 12-Preset Bit-Identity Proof (`0.0` Dormancy)

Verified byte-for-byte identity of `skeleton`, `element`, `wood`, `leaves`, `structure`, and `field` across all 12 shipped presets at `seed=7, age=12` comparing an isolated detached base worktree (`b1c115beb`) against `feat/opposite-attachment` via `artifact_digest <preset> 7 12 | sha256sum`:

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

- `cargo test --profile ci -p telperion-core --lib opposite_attachment_tests`: 12/12 passed
- `cargo test --profile ci -p telperion-core --lib opposite_fork_threshold_tests`: 1/1 passed
- `cargo test --profile ci -p telperion-core --test capability`: 11/11 passed
- `cargo test --profile ci -p telperion-core --test catalogue_identity`: 8/8 passed
- `cargo test --profile ci -p telperion-core --test generation_limit_guard`: 2/2 passed (0 unclassified sites)
- `cargo test --profile ci -p telperion-core --test parameter_reference`: 2/2 passed
- `cargo test --profile ci -p telperion-core --lib crown_tests`: 6/6 passed
- `cargo test --profile ci -p telperion-render --lib compile_size`: 2/2 passed
- `cargo test --profile ci -p telperion-core --no-default-features --lib`: 176/176 passed (6 ignored)
- `npm run build && node scripts/artifact-budgets.mjs`: passed (`dist/telperion.wasm` 1,123,255 / 1,338,000 B; `dist/presets.js` 137,936 / 200,000 B)
- `npx vitest run`: 54/54 files, 557/557 tests passed
- `npm run typecheck`: passed
- `cargo fmt --all --check`: passed
