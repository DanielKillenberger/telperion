# Friction · shared-hdr-agx-and-sky-ibl

## 2026-12-14 · the brief's requirement and its boundary disagreed

Wiring `ibl_diffuse` into `wood_ambient` and the leaf's ambient, as R2 asks, means editing `bark.wgsl`, `foliage.wgsl` and `forest_foliage.wgsl`, which the same brief forbids while `s-742` and `s-743` are open. Cost: one question to the parent and the wait for its answer. The parent chose to stay out of those files and hook the bark and leaf up afterwards. What would have removed it: the brief naming which of the two wins.

## 2026-12-14 · a test that fails on the base looked like mine

`prefix_lod::crown_coverage_is_preserved_across_prefixes` failed in the render suite at ratio 1.522 against 1.5. Nothing local says whether a test was green on the base: the gate's receipts are per suite and CI has no adapter, so this test passes there without drawing. Establishing that the base fails too (1.511) took a second checkout with its own target directory and about 12 minutes. What would remove it: fixing or re-bounding that test on master, which is outside this spec, or a gate receipt that names the tests failing on the base.

## 2026-12-14 · tests pinned to the old curve by a copy of it

`tests/environment.rs` held a CPU copy of the ACES fit and the square-root gradient, so any change to the tone curve or the sky failed it whatever the change did. About 20 minutes to restate what it promised without a second copy of the shader. It now checks the promise directly (with no glow the sun's colour moves no sky pixel), so the next curve change does not meet it.

## 2026-12-14 · local setup, reported and not specced

- The worktree had no `node_modules`; `npm ci` first, 1 minute.
- MergeFoundry's session browser has `navigator.gpu` but no adapter, so the live proof fell back to headless Chromium, and `npm run test:render` skips headless on this machine. About 10 minutes, and `index.html` needed a small script of its own (`studio-live.mjs`).
- Port 5173 was held by another worktree's dev server; mine ran on 5391.
- A shell guard refused a redirect to a path held in a variable; literal paths, 1 minute.
