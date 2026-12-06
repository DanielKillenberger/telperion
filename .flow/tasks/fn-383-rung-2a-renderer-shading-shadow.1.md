# fn-383-rung-2a-renderer-shading-shadow.1 Task 1: Calibrate bark and volumetric leaf materials across all 5 species presets

## Description
Update oregon-white-oak, european-beech, silver-birch, norway-spruce, and date-palm .values presets for authentic bark colours/relief, birch matureRadius/lenticels, natural summer foliage greens, volumetric crown shading (canopyNormal, lightWrap, diffuseTransmission, crownShade, lobeShade), palm base collar, and warm brown palm skirt.

## Acceptance
R1 passes: all 5 presets pass telperion-core validation and tests.

## Done summary
Calibrated bark, leaf, withered skirt, flare, and volumetric crown shading parameters across all five real-species preset `.values` files (`oregon-white-oak`, `european-beech`, `silver-birch`, `norway-spruce`, `date-palm`); verified catalogue validation and blend invariants (7 presets + 5 material tests green).

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits: e8daf96bb40db26f837e46028f3ba945d3012dde
- Tests: cargo test --profile ci -p telperion-core --lib presets, cargo test --profile ci -p telperion-core --lib material
- PRs: