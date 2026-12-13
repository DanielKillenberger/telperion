# Studio branch interaction · 13 Dec 2026

Brushing the age-20 Oregon white oak changed the tree pixels. On a repeat stroke after one warm-up, every RGB pixel returned to the pre-stroke value in Whole and Bare. The [inspected sheet](studio.jpg) shows off, armed, pressing, settings, pinned after orbit and released, first on desktop and then on phone.

## Live evidence

Chromium 153.0.8010.12 headless, NVIDIA Ampere WebGPU (RTX 3080, driver 620.85.02), DPR 1, production Vite preview. Seed 1, 11,862 foliage instances, wind zero. Brush 32 CSS px to the right, ending at 59.3% across and 49% down the canvas. Default radius 0.968 m and push 1. Hold 1.4 s. Read the WebGPU canvas PNG separately from the SVG and count pixels with any RGB difference from the settled baseline. Recovery sample at 750 ms. Final sample after the page stopped requesting animation frames for 500 ms, about 12.3 s from release.

| View | Canvas | Press | Recovering | Settled |
|---|---|---:|---:|---:|
| Desktop Whole | 914 × 705 | 2,292 | 1,339 | 0 |
| Desktop Bare | 914 × 705 | 2,583 | 1,676 | 0 |
| Touch Whole | 390 × 374 | 6,148 | 2,928 | 0 |

**First-use qualification.** The initial cold image and the first settled image differed at 16,680, 18,155 and 2,857 pixels respectively. The source of the first-frame difference is unverified. The zeroes above apply to a second brush after the first settled. No renderer, solver or generator changes were made.

- Inspected all six states at 1280 × 900 and 390 × 844. The canvas rectangle held through arming, brushing and pinning. The pin stayed visible through orbit and wheel zoom, and the radius and push controls edited the sphere. Escape closed settings then released the pin. The hidden desktop panel left the pill accessible. Leaf disabled the tool. Also exercised Bare, 100% wind with the slider unchanged after release, and a 10-year oak.
- At 375 × 812, tested Space to arm, touch down through open settings, the guide against sky, touch cancel, pen down/up, a pinned mobile drawer, Blend clearing the pin and Release after returning to Trees. The first phone sheet showed Dock labels through it. The final 390 and 375 px captures confirm the opaque sheet leaves the crown clear. Final runs reported no page errors, failed requests or console errors.
- Timed ten-second sweeps with a real mouse or emulated touch start followed by sinusoidal pointer moves dispatched on animation frames. Desktop baseline and active both 60.0 callbacks/s, median and p95 16.7 ms. Phone emulation baseline 59.9/s and active 60.0/s, median 16.7 ms, p95 16.7 and 16.8 ms respectively. These measure browser callback pacing, not physical display presentation or phone hardware. The timing runs preceded the phone-only settings background fix.

## Checks and review

65 focused tests across six files, typecheck, site build, seven Rust wind contact tests, generation_limit_guard and compile_size passed. The full gate passed 379 node tests and 157 core tests without geometry. Main Claude Opus 5.5 reviewed the Main Codex implementation. Round one led to fixes for camera Shift transitions, timing, additional touches and reframe hints. The explicit pointer cancellation requirement stood. Rounds two through four returned SHIP, including both mobile sheet changes. Zero findings remain open.

## Reproduce

The working harness is retained at commit `74a087cab` under this directory as `live.mjs`. Restore it locally and run from the repository root with Playwright Chromium installed. Use `npm run site:build`, serve the production preview with `npx vite preview --config vite.site.config.ts --port 5382`, and set `BROWSER_URL=http://localhost:5382`. Create `/tmp/telperion-gallery/limb-poke/`, then run `node .flow/evidence/studio-limb-contact-poke/live.mjs` once for each argument set, serially. Use no arguments for desktop, then `phone`, `bare`, `phone extra`, `sweep` and `phone sweep`. Keep other GPU tests closed. The harness writes canvas-only captures as `/tmp/poke-{desktop,desktop-bare,phone}-{cold,rest,pressing,recovering,released}.png`. Compare raw RGB triples against rest, excluding the separate guide. The phone extra run refreshes the settings still and covers the 375 px viewport, pen and drawer.

## Gate qualification

The local `telperion-heavy 8 --threads 4 -- python3 scripts/gate.py --full` run passed 988 of 1,030 Rust tests. All 42 failures belonged to rust-render. Forty-one reported device refusal during contention and the eight-device `concurrent_request` aborted. The ordinary gate then passed 10 of those 42, with 32 failures. Even the one-test-at-a-time diagnostic overlapped another browser using Vulkan and saw 42 failures. **The local gate remains red.** These runs do not isolate the fault to concurrent_request. No tests were relaxed or skipped to make the gate pass.

[Draft PR 209 CI at 32ba5e84f](https://github.com/DanielKillenberger/telperion/actions/runs/49135713841) passed six checks. The four Rust jobs reused green receipts, so CI did not run concurrent_request afresh. The subsequent changes affect only the phone settings background and width, the spec and evidence. See the PR checks for the final revision.
