# Rung 2B (`fn-384`) Results — Core Closed-Loop Pipeline Port

Date: 2026-12-04  
Branch: `rung-2-020` (worktree `/home/daniel/Projects/telperion/.worktrees/rung2`)  
Viewer: `http://127.0.0.1:8767/viewer-r2b.html?v=r2b2`

## 1. Architecture Summary

- Mounted 64 continuous physiology and form traits under `/traits/wood/*` (26 rows, wire `369..=394`) and `/traits/form/*` (38 rows, wire `395..=432`) in `crates/telperion-core/src/catalogue/mount.rs` (`Site::Traits`, automatic linear interpolation in `blend::families` and `blend::centroid`, zero species switches).
- Ported the Wasm-safe closed-loop grower, 0.5 m 9-ray light lattice, 2-order light-guided meso-twig realizer, composite spray builder, optical-area foliage packer (`MAX_INSTANCES = 32_000`), rosette stem establishment, and `/supernatural` scale/flowering/writhe support into `crates/telperion-core/src/pipeline/grow/`.
- Switched `pipeline::skeleton` (`crates/telperion-core/src/pipeline.rs`) exclusively to `grow::grow(input)` so every shipped preset and continuous family walk builds through ONE production pipeline (`pipeline::build`, `mesh::build`, `mesh::drawn`).
- Populated canonical `/traits/*` value tables across all 8 presets (`ordinary`, `oregon-white-oak`, `norway-spruce`, `silver-birch`, `european-beech`, `date-palm`, `telperion`, `laurelin`), regenerated `docs/parameters.md` and `src/browser/parameters.generated.ts`, updated `docs/generation-limits-inventory.json`, and updated `catalogue/date-palm/pins.json`.

## 2. Production Single-Threaded Timings (`--release`, median of 3 `mesh::drawn` builds)

Captured by `cargo run --release -p telperion-render --example r2b_parity -- .flow/evidence/fn-384-rung-2b-core-pipeline-port/raw/stills`:

| Preset | Age | Median `mesh::drawn` (ms) | Height (m) | Wood pts | Foliage inst | Organ florets |
|---|---:|---:|---:|---:|---:|---:|
| `ordinary` | 40 | 34.78 | 11.14 | 18,510 | 18,697 | 0 |
| `oregon-white-oak` | 40 | 36.39 | 11.44 | 22,045 | 28,343 | 0 |
| `norway-spruce` | 40 | 75.42 | 10.76 | 31,648 | 32,000 | 0 |
| `silver-birch` | 40 | 48.08 | 15.30 | 31,585 | 29,804 | 0 |
| `european-beech` | 40 | 75.58 | 9.89 | 43,103 | 32,000 | 0 |
| `date-palm` | 40 | 6.32 | 21.90 | 7,626 | 6,554 | 0 |
| `telperion` | 82 | 678.96 | 42.69 | 184,808 | 32,000 | 15,846 |
| `laurelin` | 80 | 636.99 | 41.91 | 176,049 | 32,000 | 54,642 |

Every age-40 real species builds under the 85 ms target (6.32 ms to 75.58 ms). Telperion and Laurelin build in 678.96 ms and 636.99 ms with 15,846 and 54,642 bloom florets respectively.

Sympodial relay fix (`propose.rs`): dominant relay continuation (`TAG_RELAY_DOM`) preserves `s.order` instead of incrementing to lateral order `1`, keeping `order == 0` leaders orthotropic across sympodial forks (eliminating the `seed = 42` leftward lean; `Beech@120` lean dropped from 9.6° to 2.7° and mean across 9 seeds is `(+0.01, -0.12)`).

## 3. Parity Stills & Visual Checks

Contact sheets generated from production `telperion_core::mesh::drawn` and verified via inspection:
- `raw/r2b-heroes-6.jpg`: 6 natural presets leafed (Oak, Spruce, Birch, Beech, Date Palm, Ordinary).
- `raw/r2b-bare-6.jpg`: 6 natural presets bare wood skeletons + Date Palm diamond leaf-base lattice and frond rachises.
- `raw/r2b-two-trees.jpg`: Telperion (35.67 m, silver blooms) and Laurelin (34.87 m, golden blooms), leafed and bare.
- `raw/r2b-walks.jpg`: 4 continuous family walks (`oak->palm`, `beech->spruce`, `oak->birch`, `oak->telperion` at `t = 0.0, 0.25, 0.50, 0.75, 1.0`), smooth transitions with zero switch frames; `walk_rachis` confirmed every frond leaflet and cauline leaf lies within 0.25 mm of drawn wood across all 19 walk points.

## 4. Verification Gate

- `cargo test --profile ci --workspace --no-fail-fast`: **159 suites, 1,402 passed, 0 failed, 86 ignored** (`exit 0`, log in `raw/ws-test-green.log`).
- All 5 workspace crates green: `telperion-core`, `telperion-render`, `telperion-wasm`, `telperion-jev`, `telperion-space`.
