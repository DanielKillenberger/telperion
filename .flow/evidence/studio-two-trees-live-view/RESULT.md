# studio-two-trees-live-view — result

13 Dec 2026, branch `feat/studio-two-trees-live-view` on `62a2f94b2`. No tree changed: the generator is untouched, so there are no `space_hash` lines.

## What was run

| Check | Result |
|---|---|
| `cargo test --profile ci -p telperion-render --lib -- pair:: camera:: redraw:: light::tests` | 28 passed |
| `cargo test --profile ci -p telperion-render --test bloom_light` (RTX 3080, serial) | 3 passed, 2.5 s |
| `generation_limit_guard`, `compile_size` | passed |
| `npm run render:build`, `npx tsc --noEmit` | clean |
| `npx vitest run packages/render apps/studio` | 204 passed in 19 files |
| `cargo fmt --check` | clean |

## Live proof

Headless Firefox 155 (Playwright build 1543) with `dom.webgpu.enabled`, `dom.webgpu.force-enabled` and `gfx.webrender.software`, non-fallback adapter on the RTX 3080, against `vite --config vite.site.config.ts`. MergeFoundry's browser has no WebGPU adapter and Chromium was refused a device (FRICTION.md, 1), so neither could be used. The page composites in software; the trees are drawn by the GPU.

Sheets: [four phases, 1280×900](phases-desktop.jpg) · [overlap from each side, Frame both, chooser](views-desktop.jpg) · [390×844](phone.jpg). Full-size PNGs are in `/tmp/telperion-gallery/two-trees-live/` on the desk.

- **R1.** One press from the header at both sizes. Before entry the Studio held a beech at seed 7, bare view, camera turned by hand; after Back to Studio the screenshot differs from the one before by 28 pixels of 1,152,000 on desktop and 48 on the phone, all in the build-time figure.
- **R2, R8.** `window.telperionLiveDevices` was 1 after entry, after return, and after ten enter and exit cycles. The stage test holds the single frame handle, no submission during 100 seeks and playback, and no callback scheduled when held and calm.
- **R3, R5, R10.** `a_pair_shares_light_both_ways_and_one_seekable_clock`: light crosses in both directions onto a neutral partner, two neutral trees do not change with time, dew moves with the clock and returns exactly, and differing scenes and non-whole views are refused.
- **R4.** Phase jumps showed `Silver Peak · 0.0 s`, `First Mingling · 7.0 s`, `Gold Peak · 14.0 s`, `Second Mingling · 21.0 s`, with matching `aria-valuetext`. `the_shipped_pair_mingles_at_the_quarters_between_its_peaks` derives them from the rows.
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

The pair's draw holds the display's 17.1 ms. The misses are the browser's: a frame that changes the page and presents the canvas together takes Firefox's software compositor three to five refreshes, and every seek is such a frame. The median passes, p95 is 0.3 ms over and seek p95 1 ms over. On a hardware-composited browser this needs measuring again; none on this desk gets a device.

## Not done

`tests/browser/render.mjs` has no paired flow: it is Chromium-only and could not be run here. The gate and review results are in the pull request.
