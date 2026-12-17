# Adventitious aerial roots • phase 1 audit

17 Dec 2026, base `eaac34859fa7c1b10d593ec9c22a5c5f1f67d63d`. Main Codex, gpt-6.3-astra high, selected by the operator. The host approved the proposed design and wires 406–408 after the source inspection.

## Previous measurements

The host's `species-500-gap-audit/RESULT.md` ranks elevated root origins fourth, effort L. Its 18/500 is a coverage estimate. The report describes 30 targets, including alternate trials. I matched its findings to the same worktree's `raw/cases.json` and `raw/metrics` at this base. All below used seed 1, plate 1, exposure 1 and cambial fluting 1. Runs include forks.

| Probe | Starting preset and age | Runs | Reported limit |
|---|---|---:|---|
| 1 Banyan | Oregon white oak 28 | 14 | Broad head, all support at collar |
| 2 Red mangrove | European beech 19 | 21 | At buttress 30, reach 40 and sinuosity 1.5, fins at grade, no arch |
| 3 Strangler fig | Oregon white oak 25 | 16 | Basitony 1, 28 relief sites, 30 fillets, solid stool without returning roots or fused hollow sleeve |
| 8 / 8a Bald cypress | Norway spruce 24 | 46 / 134 | Raising count 9→16, buttress 9→30 and reach 20→40 with forking 3 adds grounded wood without knees |
| 13 / 13a Screwpine | Date palm 18 / 11 | 12 / 12 | Neither the 120° rosette nor the 137.5° sword crown has props. The latter hides roots under its foot |

## Source inspection

Paths relative to `crates/telperion-core/src/` at the base.

- `pipeline/grow/convert.rs:584–614,1045–1065` has segment birth, order, lineage and node mapping before root layout on the scaled, posed tree. Sample one biological segment independently of the number of rendered subdivisions.
- `pipeline/roots.rs:308–338,771–940` dives to −2.25 radii and gates all roots on plate, count and reach. Its biomass fit counts parentless runs as collar primaries. `tree/roots.rs` can name a parent root only. `pipeline/surface/buttress.rs:46–118` derives the flare from primary collars, with a finite descriptor array specific to those ribs.
- `pipeline/surface/rings.rs:481–552` already sweeps every root sample. `surface/curve.rs:273–338` under that pipeline maps primary roots to the trunk and only visits shoot paths for fillets. Its tissue lookup assumes every fillet has a shoot path. `surface/curve/fillet.rs:233–263` excludes roots and expects the child's first along-distance on the bearer, with support fading in above 25 mm radius.
- `roots_volume`, `surface/section.rs`, the curve error ladder and both GPU emitters use the surface-root oval. At y ≥ r its inferred half-width is r/32. A separate section designation is needed for round elevated runs while retaining below-grade emission. `motion.rs` and `wind/rig.rs` use root identity for compliance and trunk attachment. Both endpoints need verification under motion.

Only proposal and evidence changed. Phase 1 skips implementation review under the repository's evidence-only rule. The requested implementation review remains pending.

## Development checks

The branch adds three continuous traits to the existing grower and keeps the roots in the existing side table and wood sweep. The active grower preserves young segment endpoints so annual creep can move a socket without dragging an established foot. The [matched dormant digests](DORMANCY.md) cover native output and Hero stills. Catalogue names, bounds and defaults change as intended. All eight catalogue identity checks passed with the four metadata digests updated.

Initial focused run on the RTX 3080 passed seven tests covering flat and sloped ground, allocation, wind, CPU vs Hero fillets, Forest packing and emission, and streaming eight trees. Maximum vertex difference was 0.00000381 m, minimum normal dot 1.000000 as printed. The Wasm plate-zero and wind test passed. The first shared-machine ABBA compared median total frame times of 2.24925 to 2.20605 ms for Hero and 2.824 to 3.295 ms for Forest. A GPU load spike of 87% between runs and visible contention in the wide views warrant an isolated measurement. This first run fails the Forest limit.
