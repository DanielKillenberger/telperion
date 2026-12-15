# Result: `opposite-attachment`

## Summary

Implemented the **Opposite & Decussate Leaf + Branch Attachment** botanical capability (`opposite-attachment`) in Telperion's continuous tree space without modifying any shipped `.values` preset, pin file, or renderer shader:

- Moved `"opposite-attachment"` from `capability::UNEXPRESSED` to `capability::EXPRESSED` (`crates/telperion-core/src/capability.rs`).
- Added `/traits/form/oppositeBranching` (`[0, 1]`, default `0.0`, wire `466`, `Site::Traits` rank `43`) to continuously transition structural lateral emission (`propose.rs`, `sinks.rs`, `convert.rs`) and meso-twig branching (`twigs.rs`) from alternate/spiral (`0.0`, bit-identical to `master`) to opposite-decussate paired shoots (`1.0`): paired laterals at matching axial height (`Δs = 0`), `180°` opposite azimuth, and `90°` decussate twist between consecutive nodes (both intra-flush and across consecutive annual continuation flushes), with smooth zero-length/zero-recruitment twin emergence on fixed-seed walks.
- Added `/canopy/oppositeLeaves` (`[0, 1]`, default `0.0`, wire `467`, `Site::Canopy` rank `16`) to continuously transition broadleaf composite shootlets (`spray.rs`), carried foliage packing (`foliage_pack.rs`), and station-based placement/planning (`station.rs`, `plan/stations.rs`, `plan.rs`, `placement.rs`, `prepared.rs`) from alternate/spiral (`0.0`, bit-identical to `master`) to `180°` opposite-decussate paired leaves (`1.0`) rotating `90°` at each successive station while conserving modeled optical leaf area (zero double-leaf explosion).
- Updated catalogue count (`466 -> 468`), regenerated `docs/parameters.md`, `src/browser/parameters.generated.ts`, and `src/browser/presets.generated.ts`, refreshed `catalogue_identity.rs` digests and `suite::sweep::HELD`, and added frozen library entry hydration in `apps/studio/trees.ts` (`tests/public-library.test.ts`).

## Synthetic Visual Proof Specimens (RTX 3080, 1024×1024 WebGPU Studio)

Captured via:
`flock /tmp/telperion-gpu.lock env VK_LOADER_LAYERS_DISABLE=~implicit~ cargo test --profile ci -p telperion-render --test opposite_attachment_gallery -- --ignored --nocapture`

Full-resolution `1024×1024` PNGs saved under `/tmp/telperion-gallery/opposite-attachment/` and visually inspected:

| Specimen | Variant | Curve Runs | Foliage Instances | Height | Visual Inspection |
|---|---|---:|---:|---:|---|
| Synthetic European Ash / Olive (age 36, seed 42) | `0.0` baseline | 8,348 | 17,383 | 9.56 m | Alternate staggered limbs & single leaves |
| Synthetic European Ash / Olive (age 36, seed 42) | `1.0` opposite | 21,490 | 19,276 | 7.96 m | Unmistakable `180°` opposite scaffold & twig pairs, `90°` decussate cross, opposite paired leaves |
| Synthetic Sugar Maple / Dogwood (age 18, seed 7) | `0.0` baseline | 2,056 | 3,182 | 4.73 m | Alternate staggered branches & single palmate leaves |
| Synthetic Sugar Maple / Dogwood (age 18, seed 7) | `1.0` opposite | 4,885 | 3,034 | 4.31 m | Unmistakable `180°` opposite branch/twig forks & paired palmate leaves with conserved leaf count |

![Synthetic European Ash / Olive 0.0 vs 1.0 comparison](ash-olive-comparison.jpg)
![Synthetic Sugar Maple / Dogwood 0.0 vs 1.0 comparison](maple-dogwood-comparison.jpg)

## Verification

- `cargo test --profile ci -p telperion-core --lib opposite_attachment_tests`: 9/9 passed
- `cargo test --profile ci -p telperion-core --test capability`: 11/11 passed
- `cargo test --profile ci -p telperion-core --test catalogue_identity`: 8/8 passed
- `cargo test --profile ci -p telperion-core --test generation_limit_guard`: 2/2 passed (0 unclassified sites)
- `cargo test --profile ci -p telperion-core --test parameter_reference`: 2/2 passed
- `cargo test --profile ci -p telperion-core --lib crown_tests`: 6/6 passed (all 12 shipped presets bit-identical)
- `cargo test --profile ci -p telperion-render --lib compile_size`: 2/2 passed
- `cargo test --profile ci -p telperion-core --no-default-features --lib`: 175/175 passed (6 ignored)
- `npm run build && node scripts/artifact-budgets.mjs`: passed (`dist/telperion.wasm` 1,122,462 / 1,338,000 B; `dist/presets.js` 137,936 / 200,000 B)
- `npx vitest run`: 54/54 files, 557/557 tests passed
- `npm run typecheck`: passed
- `cargo fmt --all --check`: passed
