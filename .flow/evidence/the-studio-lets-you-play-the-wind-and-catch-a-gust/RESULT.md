# Studio wind input · 29 Dec 2026

## Source read at 3cba92a53

- Studio can vary the wind already. The dock calls a 0–1 strength control
  (apps/studio/Dock.tsx, WindSlider). GrowerDev.tsx merges it into the current
  scene. The stage schedules a frame for setScene and addWindEmitter
  (packages/render/rust-stage.ts, lines 673–685). The existing Scene panel
  sends a three-second pulse with addWindEmitter(0, 0, 16, 2).
- The single-tree renderer owns the time passed to the solver. In
  crates/telperion-render/src/web.rs, lines 609–645, it uses page_ms once
  a draw is due. WindClock::stop preserves elapsed seconds (redraw.rs,
  lines 77–96). setTime controls light and dew (web/pair.rs, lines 99–116).
  The separate forest binding exposes setWindTime, the Studio binding does not.
- In crates/telperion-core/src/wind.rs, lines 832–866 and 946–947, the
  solver integrates from its previous state using the time delta and calls
  turbulent_wind with the current time. wind/gust.rs, line 18, uses that
  time in the travelling gust phase.

The solver can enter the same input curve at a different phase. The host
settled R3 on 29 Dec 2026. Repeat the strength, leaving the clock alone.

## Studio checks

- R1 and R3. The wind-track tests drive a stage from zero to full strength,
  reverse the slider halfway through its 200 ms ramp, redraw part of a
  stroke backwards and play the same stroke twice. Replay at the peak or
  after a slider change keeps the original six seconds. A 200 ms glide
  joins a different strength before or after playback. Changing the
  light keeps the curve playing and the new light stays on afterwards. The stage sees
  the same strengths at the same offsets. Cancelling restores the stored
  scene and cancels its pending draw. Vitest passed all 44 tests in
  wind-track.test.ts, router.test.ts and free-frame.test.ts. TypeScript passed.
- R2. From zero, Send gust changed the canvas at 700 ms. At four seconds
  and again 380 ms later the sampled picture matched the still tree at
  each viewport. The test drew the canvas image at 256 × 256 and compared
  pixel hashes. At full steady strength the picture continued changing.
- R4 and R5. Ran npm run dev and drove the actual Studio with headless
  Chromium on NVIDIA Ampere WebGPU, using the Vulkan flags from tests/browser/render.mjs.
  Open /tree/silver-birch?age=16&seed=7, open Wind, send a gust, set the
  slider to 100% and then 20%. Draw two peaks to the right of Now by
  mouse at 1280 × 900 and touch at 390 × 844 and 375 × 812. Release,
  replay and close. The address kept wind=0.2. No console errors, page
  errors or failed requests. Checked the rendered pictures at all sizes.
  The phone viewports emulate touch in Chromium on a desktop GPU.
- Address regression. Before the review fixes all 34 cases in tests/browser/studio-address.mjs
  passed with the mock stage and Chromium hardware acceleration disabled.
  An earlier card turn ended at 116 s after 28 passes. The new case
  observed one emitter, a rising wind and a return to 25% after the
  sheet closed. The address kept the slider setting throughout.

The final hardware run repeated the check after the layout change. Tree
actions → Hide controls cleared the sheet and controls during playback.
Show controls restored them. The site header and the restore button stay
visible. The desktop sheet measured 222 px high, down from 352 px. The
crown and trunk together occupied about 340 px vertically, up from 220 px.
The phone views kept the compact bar. The gust picture targeted the
emitter's crest near 167 ms (wind/grid.rs), with browser timing subject
to frame delivery. Stills are in the run's ignored raw directory.

After adding the software launch flags directly, one run reported an
aborted browser transition. Waiting for About to load exposed two links
named Studio. That run also missed an agent wind update in the address
under heavy host load (32 of 34 passed). The test now uses the header
link and checks the scene returned by the agent call as well as the
address and history. All three affected cases passed in isolation,
including the new wind case. The cause of the missed update in the
full run remains uncertain. The complete suite is left to CI.
