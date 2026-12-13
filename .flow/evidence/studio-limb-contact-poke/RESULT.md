# First-drag redesign · 13 Dec 2026

Choose **Push branches**, drag across the crown, then lift. **Orbit** restores camera drag. [Inspected captures before the final halo polish](studio.jpg) show the first stroke before, during and after release on Oregon white oak and Silver birch, desktop above phone. The earlier design and evidence remain at `4fb636c1c`.

## What changed in use

The old tool hid camera mode and placed one sphere midway through the tree. The solver applies (1 − distance/radius)² to deformed limb chords, so a bough three quarters of a radius from the centre received only 1/16 of the force. Rust accepts a vector of spheres without a fixed count. The new brush overlaps them through the projected depth of the bounds. Radius is 17% of the largest tree extent, spacing at most 75% of that radius, push 8 per sphere in wind-drag units. Existing torque saturation and stiffness still decide the bend. A leaf outside the simulated limbs may still be out of reach. The guide shows the gesture, with no claim of a hit.

I tried outer edge, mid-canopy, slow, brisk and foreground strokes on the same four trees before and after. For the first oak edge stroke from (314,448) to (229,480) in ten mouse steps, 608 canvas pixels crossed a summed absolute RGB change of 60 after a 280 ms hold with the old brush, versus 7,334 with the new one. For a separate five-step swipe from (344,360) to (558,386) with immediate release, 12,596 pixels crossed that threshold 260 ms later. The tip travels about 65 desktop pixels in the steady oak example. Mid-canopy movement also read clearly on Silver birch, Norway spruce and European beech. Successive exploratory strokes overlapped recovery, so those trials are qualitative.

## Recovery and pacing

Hardware WebGPU, RTX 3080, driver 620.85.02, headless Chromium 153.0.8010.12 reporting NVIDIA Ampere, DPR 1. Production Vite preview, seed 1, age 20, Whole, wind zero. Drag in 24 steps from (47.8%,40.5%) to (57%,37.7%) of the canvas and hold 880 ms. Record the first gesture, wait for 500 ms without new animation requests and repeat. Count changed RGB pixels from the WebGPU canvas alone, excluding the SVG and controls.

| Tree and canvas | Cold → first drag | Cold → settled | Warm → repeat drag | Warm → settled | Repeat settle |
|---|---:|---:|---:|---:|---:|
| Oak 914 × 705 | 87,245 | 16,680 | 85,802 | 0 | 22.6 s |
| Birch 914 × 705 | 112,560 | 46,086 | 111,299 | 0 | 26.6 s |
| Oak 390 × 374 touch | 24,629 | 2,857 | 24,445 | 0 | 23.1 s |
| Birch 390 × 374 touch | 31,937 | 8,194 | 31,765 | 0 | 26.6 s |

The first cold render differed from the first settled image, as in the original draft. Its cause remains unverified. Exact recovery applies to warmed calm, including the phone oak repeat measured before a CSS-only spacing and hover correction. The final phone oak first stroke was recaptured after that correction. No Rust changes.

Ten-second sinusoidal sweeps started with a captured pointer and dispatched movement on animation frames. Desktop baseline and active both averaged 60.0 callbacks/s with 16.7 ms median and p95. Touch emulation also averaged 60.0/s, median 16.7 ms with p95 16.7 ms idle and 16.8 ms active. This measures callback pacing on the RTX 3080. Physical display presentation and phone hardware were unmeasured.

## Inspection and checks

All 14 full-size PNGs are under `/tmp/telperion-gallery/limb-poke-v2/`. I inspected both mode selections, the cue, arrow, tree response and return on 1280 × 900 and 390 × 844. The canvas rectangle stayed fixed throughout each stroke. The first phone proof caught a clipped cue and poor selected-button contrast on hover. Rechecked both after the fix, plus the 375 × 812 layout, touch cancellation, mobile drawer, hidden desktop panel, Escape, Leaf and a return to camera drag. Final captures had no page errors, failed requests or console errors.

71 focused Vitest checks passed across the six files in the spec. Typecheck and the production site build passed. The original branch also passed seven Rust wind contact tests, both guards, 379 node tests and 157 core tests without geometry.

On Bare oak a repeat drag changed 54,623 pixels and settled to zero difference in 23.6 seconds. Wind stayed at 100% through another stroke and the released tree kept moving. Space selected Push. Pen down and lift showed and cleared the guide. Blend disabled the tool and returning to Trees restored Orbit. A separate pen check timed out at launch during competing GPU use and passed after a slot cleared.

Main Claude Opus 5.5 (high, Main Claude only) reviewed Main Codex’s revised code at `50e03ef38` and returned SHIP in round five, zero open. S7 suggested announcing brush availability while the mobile drawer hides the tool. Declined because the brush remains unavailable throughout that interval. The draft records the review history.

## Final halo polish · 13 Dec 2026

Daniel liked the branch response and found the rotating arrow jittery. The final guide translates a translucent circle without rotating. The solver, contact samples and stroke direction are unchanged. Two regression tests failed before removal and passed afterward. One checks the guide markup. The other verifies identical projected halos with opposite physical pushes at the same point. All 73 focused tests, typecheck and the production build passed. The v2 sheet above still shows the earlier arrow. The optional hardware check was inconclusive. Studio reported GPU startup failure before Push became available, including after the other headless browser exited.

## Reproduce

Run `npm run site:build` and serve `npx vite preview --config vite.site.config.ts --port 5382`. Recover `verify.mjs` from this directory at commit `55e0db5c1` into the same directory under ignored `raw/`. With Playwright Chromium installed, run `node .flow/evidence/studio-limb-contact-poke/raw/verify.mjs` first with no arguments, then with `phone`. Serialize GPU launches. The script uses GL compositing with Vulkan WebGPU and prints the adapter and three counts for each sample (changed RGB pixels, pixels meeting the 60 threshold and summed RGB difference). The original sweep procedure at `74a087cab` works with its readiness selector changed to `.gd-canvas-tools button:last-of-type:enabled` and `BROWSER_URL=http://localhost:5382`.

## Gate qualification

The local `telperion-heavy 8 --threads 4 -- python3 scripts/gate.py --full` run passed 988 of 1,030 Rust tests. All 42 failures belonged to rust-render. Forty-one reported device refusal during contention and the eight-device `concurrent_request` aborted. The ordinary gate then passed 10 of those 42, with 32 failures. Even the one-test-at-a-time diagnostic overlapped another browser using Vulkan and saw 42 failures. **The local gate remains red.** These runs do not isolate the fault to concurrent_request. No tests were relaxed or skipped to make the gate pass.

[The earlier draft CI](https://github.com/DanielKillenberger/telperion/actions/runs/49135713841) passed six checks, reusing green receipts for four Rust jobs. The host waived another local Rust run for this Studio-only revision. [Draft PR #209 checks](https://github.com/DanielKillenberger/telperion/pull/209/checks) track the pushed revision.
