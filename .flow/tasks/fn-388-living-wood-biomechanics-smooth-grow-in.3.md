# fn-388-living-wood-biomechanics-smooth-grow-in.3 Add opt-in portable motion rig contract in core and GPU wind consumer in render + harness

## Description
TBD

## Acceptance
- [ ] TBD

## Done summary
Implemented the portable core motion contract (`MotionRig` on `TreeMesh` + opt-in `MotionHierarchy` / `MotionLimb` via `Request::motion`) in `telperion-core` without running any animation loop in core, and consumed it in `telperion-render` (`SceneRow` wind fields, lockstep `wind_offset` in `common.wgsl` / `wood.wgsl` / `foliage.wgsl`, idle-dormant `web.rs` clock) plus a Wind slider in `harness/GrowerDev.tsx`.

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits: 2f52f7031
- Tests: cargo test --profile ci -p telperion-core --lib motion::tests, cargo test --profile ci -p telperion-core --test generation_limit_guard, cargo test --profile ci -p telperion-render --lib, cargo test --profile ci -p telperion-render --test wind_motion --test bark_distance --test bark_occlusion --test bark_resolution --test walk --test boundary, npx vitest run harness/grow-in.test.ts harness/panel.test.ts harness/rows.test.ts harness/look.test.ts src/browser/render.test.ts
- PRs: