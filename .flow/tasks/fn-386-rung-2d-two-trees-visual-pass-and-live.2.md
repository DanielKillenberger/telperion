# fn-386-rung-2d-two-trees-visual-pass-and-live.2 Verify live headless WebGPU browser harness

## Description
TBD

## Acceptance
- [ ] TBD

## Done summary
Updated `tests/browser/render.mjs` to match the GPU-wood harness stats format (`foliage instances` + drawn frame stats) and `#gd-age` dial (replacing legacy `wood tris` / `#gd-height`), aligned `judgeOrbit` inclusive threshold with the 16.7 ms comment (`<= ORBIT_P95_MS` for 100 us-quantized 60 Hz rAF), and verified `RENDER_HEADLESS=1 npm run test:render` end-to-end on RTX 3080 hardware WebGPU in headless Chromium: PASS across all 8 presets, age dial, 3 views (`whole`/`bare`/`leaf`), oak + spruce GPU timing and 601-frame 60 fps orbit sessions, and software-adapter refusal.

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits: da32ca35d
- Tests: RENDER_HEADLESS=1 RENDER_EVIDENCE=.flow/evidence/fn-386-rung-2d-two-trees-visual-pass-and-live/raw npm run test:render
- PRs: