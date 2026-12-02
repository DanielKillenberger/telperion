# fn-382-rung-1b-fixed-seed-continuous-parameter.2 Slice 2: Continuous rosette + diamond leaf-base realization and date-palm stills

## Description
Integrate continuous apical rosette fronds, rachises, acanthophylls, withered skirt, and 256 diamond leaf bases in bench/src/adapter.rs (dormant at zero on woody species), benchmark age-40 palm realization, render 3-seed bare/leafed palm stills on PR #163 camera framing, and verify visually against references and sheet-palm-whole.jpg.

## Acceptance
R1 and R3 pass: age-40 palm realizes in <20 ms (target <15 ms), matches PR #163 and nature references, with zero regression on oak/spruce/birch/beech.

## Done summary
Integrated continuous apical rosette fronds, rachises, acanthophylls, withered skirt, and 256 diamond leaf-base boots via telperion_core::pipeline::executor::expand (cauline=0.0, dormant on woody species). 12-seed age-40 date-palm benchmarks at 3.4 ms grow + 12.0 ms full CPU realization = 15.3 ms total (7,626 curve pts, 6,554 leaf inst); 24/24 unit tests passing; sheet-palm-40.jpg visually verified.

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits: 00ba1aa4d70a9c311f6ed2d5d186222bbdeb0e0d
- Tests: cargo test --manifest-path bench/Cargo.toml --release --features stills
- PRs: