# fn-388-living-wood-biomechanics-smooth-grow-in.2 Add smooth sub-year grow-in playback in harness

## Description
TBD

## Acceptance
- [ ] TBD

## Done summary
Updated harness/grow-in.ts to step 3 sub-year unfolding frames per year (0.78, 0.88, 1.0 at 60 ms floor) while keeping 12-month play-the-year cadence unchanged; updated and passed harness/grow-in.test.ts (3/3).

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits: 413f83c46
- Tests: npx vitest run harness/grow-in.test.ts
- PRs: