# studio-two-trees-live-view — result

13 Dec 2026, branch `feat/studio-two-trees-live-view` on `62a2f94b2`. No tree changed: the generator is untouched, so there are no `space_hash` lines.

## What was run

| Check | Result |
|---|---|
| `cargo test --profile ci -p telperion-render --lib -- pair:: camera:: redraw:: light::tests` | 27 passed |
| `cargo test --profile ci -p telperion-render --test bloom_light` (RTX 3080, serial) | 3 passed, 2.5 s |
| `generation_limit_guard`, `compile_size` | passed |
| `npm run render:build`, `npx tsc --noEmit` | clean |
| `npx vitest run packages/render apps/studio` | 204 passed in 19 files |
| `cargo fmt --check` | clean |
| `scripts/gate.py` under `telperion-heavy 8 --threads 4` | package, node, core and Wasm suites green; render and tune suites not green on this desk (see Gate) |

## Live proof

Headless Firefox 155 (Playwright build 1543) with `dom.webgpu.enabled`, `dom.webgpu.force-enabled` and `gfx.webrender.software`, non-fallback adapter on the RTX 3080, against `vite --config vite.site.config.ts`. MergeFoundry's browser has no WebGPU adapter and Chromium was refused a device (FRICTION.md, 1), so neither could be used. The page composites in software; the trees are drawn by the GPU.

Sheets: [four phases, 1280×900](phases-desktop.jpg) · [overlap from each side, Frame both, chooser](views-desktop.jpg) · [390×844](phone.jpg). Full-size PNGs are in `/tmp/telperion-gallery/two-trees-live/` on the desk.

- **R1.** One press from the header at both sizes. Before entry the Studio held a beech at seed 7, bare view, camera turned by hand; after Back to Studio the screenshot differs from the one before by 28 pixels of 1,152,000 on desktop and 48 on the phone, all in the build-time figure.
- **R2, R8.** `window.telperionLiveDevices` was 1 after entry, after return, and after ten enter and exit cycles. The stage test holds the single frame handle, no submission during 100 seeks and playback, and no callback scheduled when held and calm.
- **R3, R5, R10.** `a_pair_shares_light_both_ways_and_one_seekable_clock`: light crosses in both directions onto a neutral partner, two neutral trees do not change with time, dew moves with the clock and returns exactly, and differing scenes and non-whole views are refused.
- **R4.** Phase jumps showed `Silver Peak · 0.0 s`, `First Mingling · 7.0 s`, `Gold Peak · 14.0 s`, `Second Mingling · 21.0 s`, with matching `aria-valuetext`. `apps/studio/two-trees.test.ts` derives the four instants from the shipped rows, and `light::tests::the_two_lights_cross_twice_and_repeat` holds the equal gains at both crossings for any rows.
- **R6.** Telperion beside Oregon white oak drew with the clock kept and the four phase buttons gone.
- **R7.** Both crowns whole at both sizes on opening. After orbit and zoom, Frame both returned a picture within 344 pixels of the opening one on desktop (the button's hover) and 1,751 on the phone.
- **R11.** All twenty stills looked at. Silver and gold read apart, dew falls under the tree at its peak, the ground carries each light, each crown hides the other from its own side. No console error or WebGPU validation error at either size.
- **R12.** Reduced motion opened held at `Silver Peak · 0.0 s` with seven enabled controls, and played when asked.

## After review round 1

Six findings fixed and checked live on the same browser: a needle in the leaf view and a camera moved by hand in Blend each came back from the pair within 62 and 304 pixels of the screenshot before (the build-time figure); with the drawer closed the entry read `Growing the Two Trees…` while the pair grew; an oak beside a beech asked for no frame callback in 2 s, and the clock came back held when Laurelin returned. The stage test refuses a pair under a timing session.

## R9 — measured, not met as written

Desktop, 1280×672 canvas at pixel ratio 1, quiet desk.

| | median | p95 |
|---|---|---|
| Frame interval, pair playing, clock strip not painted | 17.1 ms | 17.1 ms |
| Frame interval, pair playing, strip written every frame (first build) | 66.3 ms | 83.5 ms |
| Frame interval, pair playing, strip written ten times a second (shipped) | 17.1 ms | 50.3 ms |
| Frame interval, single Telperion or Laurelin, own light playing | 17.1 ms | 34.1 ms |
| Seek to next frame, 100 seeks while held | 74 ms | 101 ms |

Entry took 2.3 s cold and 2.1 s warm; the return took 1.0 s.

The pair's draw holds the display's 17.1 ms. The misses are the browser's: a frame that changes the page and presents the canvas together takes Firefox's software compositor three to five refreshes, and every seek is such a frame. The median passes, p95 is 0.3 ms over and seek p95 1 ms over. On a hardware-composited browser this needs measuring again. The host kept the thresholds and approved this disposition on 13 Dec 2026: R9 stays open, the review finding on it (S7) is declined for this reason, and the pull request carries the re-measurement as its open item. The host's Chromium flag set (FRICTION.md, 9) was not measured: the card was held by other sessions and the desk stood at load 77.

## Gate

Two runs, both on a card other sessions were drawing on.

- **Run 1** (`5f2c58d13`, four tests at once): package check 4 s, node 55 s, core without geometry 60 s, test run 196 s. 288 tests failed, 287 of them with `the GPU device was refused on the device request: Parent device is lost` (kernel `NV_ERR_STATE_IN_USE`, the driver's two-device cap).
- **Run 2** (`658a76653`, the failed set alone, one test at a time): 133 of 145 passed. `concurrent_request::devices_asked_for_at_once_all_arrive` asks for several devices at once and died with SIGSEGV under the two-device cap, the failure the owner named as local to this driver. Ten were refused a device again (`thinning` 2, `timing` 2, `transmission`, `twig_coverage` 2, `wind_motion`, `telperion-tune::pictures` 2) while this session's own Chromium probe was on the card. One was a real failure: `conformance::the_renderer_library_never_names_a_family`, because two unit tests added under `src/` read the shipped rows through `telperion_core::presets`. They now use rows written in the test, and the one in `pair.rs` that repeated `the_two_lights_cross_twice_and_repeat` is deleted. The conformance test passes.

The core and Wasm suites hold green receipts. The render and tune suites have none: the host stopped further local GPU runs while another session's renders hold the card, and GitHub Actions carries the full suite.

## Review

Codex (`gpt-6.3-astra`), three lenses in round 1 and the correctness reviewer after it.

- Round 1 on `5f2c58d13`: NEEDS_WORK, six findings, all fixed in `658a76653`.
- Round 2 on `658a76653`: the six resolved; S7 (R9's thresholds not shown met) open, declined as above.
- Round 3 on `b2218b5a9`: SHIP, the decline accepted; one nit (S8, this section's count of run 2), fixed here.
- Round 4 on `4657f6582`, the merge with master: NEEDS_WORK, S9 and S10, both fixed.

## After merging master (PR #208, PR #209)

PR #209's branch brush met the pair in `rust-stage.ts`, its test and `GrowerDev.tsx`. Resolved so the brush is off beside a second tree and back on return; `rust-stage.test.ts` gained a test that fails without it.

Review round 4 found two more places where master's new features met the pair, both fixed: Push chosen before the pair came back as Orbit (S9), and PR #208's hosted AI session could change the view or the scene under the pair (S10). The brush now rests and keeps its mode; every relay tool is refused by name while the pair is up.

Live, same Firefox, 1280×900 and 390×844: Push chosen, a branch pressed (guide `pressing`), Two Trees entered (no brush control, no guide, one device), orbited, Back to Studio: Push still chosen, a branch pressed again, no alert, no console message. The relay's refusal is held by `mcp-client.test.ts` and was not driven live: that needs the hosted worker.

`tsc` clean; `vitest run apps/studio packages/render workers` 264 passed in 24 files; package check within its ceilings.

## Not done

`tests/browser/render.mjs` has no paired flow: it is Chromium-only and could not be run here. Later review rounds are in the pull request.
