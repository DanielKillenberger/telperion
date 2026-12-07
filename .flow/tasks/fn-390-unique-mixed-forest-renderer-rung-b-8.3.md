# fn-390-unique-mixed-forest-renderer-rung-b-8.3 8-tree forest_grove stills, GPU timing comparison, Codex review, and CI gate

## Description
TBD

## Acceptance
- [ ] TBD

## Done summary
Task 3 completed:
- Built `crates/telperion-render/examples/forest_grove.rs` (8 genuinely unique trees across 4 species, 380,149 uncapped leaves), inspected all `1280x720` stills (establishing, wide tiered vs all-Hero parity, spatial wind gust), and recorded 1080p RTX 3080 GPU timings (`wide-all-hero` 24.18 ms -> `wide-tiered` 9.15 ms -> `wide-all-mid` 5.53 ms -> `wide-all-far` 1.87 ms).
- Completed Codex review (`gpt-6-astra`) to `<verdict>SHIP</verdict>` after fixing all 5 findings with regression tests.
- Recorded evidence in `.flow/evidence/fn-390-unique-mixed-forest-renderer-rung-b-8/SUMMARY.md`.

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits:
- Tests: cargo run --profile ci -p telperion-render --example forest_grove, cargo test --profile ci -p telperion-render --test forest, cargo test --profile ci -p telperion-render --lib, cargo test --profile ci -p telperion-render --test conformance, cargo test --profile ci -p telperion-render --test prefix_lod, cargo test --profile ci -p telperion-render --test shadow, cargo test --profile ci -p telperion-render --test sun_cache, cargo fmt --all --check
- PRs: