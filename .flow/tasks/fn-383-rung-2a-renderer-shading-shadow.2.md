# fn-383-rung-2a-renderer-shading-shadow.2 Task 2: Upgrade shadow map resolution/PCF, non-bloated casters, and foliage shading in telperion-render

## Description
Raise shadow map RESOLUTION to 2048, set default casterStride=1.0 and shadowFilterTexels=2.0, stabilize sub-pixel needle/leaflet grazing lighting in foliage.wgsl, and keep telperion-render + bench tests green.

## Acceptance
R2 passes: cargo test --profile ci -p telperion-render and bench stills tests pass with zero warnings.

## Done summary
TBD

## Evidence
- Commits:
- Tests:
- PRs:
