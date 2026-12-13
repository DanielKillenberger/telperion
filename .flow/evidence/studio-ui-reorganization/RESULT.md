# Studio UI Reorganization — Verification Result

## Summary

Replaced ambiguous Studio drawer tab labels with clear workflow names (`Trees`, `Blend`, `Sculpt`, `All Traits`, `AI Fit`, `Scene`), added a 1-line orientation strip below the tab bar, reorganized every tab into scannable sections, fixed a pre-existing desktop tab-bar overflow (`Light & Stage` clipped past the `360px` drawer by 9 px), fixed a pre-existing CSS bleed bug where `.exploring .scroll` overrode `hidden` and rendered `Fit` above `Explore`, and fixed stretched checkbox alignment in `AI Fit`. Kept `apps/studio/dials.tsx` and `apps/studio/Lighting.tsx` untouched for conflict-free merge with the parallel `studio-color-pickers` branch.

## Old → New Tab Map

| Old Tab | New Tab | Tab Cue | Key Panel Changes |
|---|---|---|---|
| `Trees` | `Trees` | Built-in species, community library, and saved looks | Structured into **Built-in Species** (`8 presets`), **Community Library** (`Browse Library`, `Publish to Library`, active `?tree=` provenance), and **Saved Looks** (`Save look`, `Copy share link`, saved list, `?look=` controls). |
| `Explore` | `Blend` | Morph between 2 or 3 species in continuous tree space | Heading `Tree-Space Blend`; `Take into Dials →` → `Edit in Sculpt →` (switches to `Sculpt`); `N differing traits`; fixed hidden `AI Fit` bleed bug. |
| `Studio` | `Sculpt` | Curated controls for shape, bark, leaves, and fantasy | Renders `<Studio />` (`Quick sculpt`) without editing `dials.tsx`. |
| `Catalogue` | `All Traits` | Search and fine-tune every engine parameter | Added `All Traits` heading above `<Dials />` without editing `dials.tsx`; updated `Catalogue` references in `apps/studio/fit/session.ts` and `docs/tuning-harness.md`. |
| `Fit` | `AI Fit` | Fit a tree from research notes and reference photos | Heading `AI Fit` with `Step N` pill badge; fixed `Use Vite middleware` checkbox alignment; divider above `Timeline`; updated `docs/tuning-harness.md` and `.claude/skills/fit-tree/SKILL.md`. |
| `Light & Stage` | `Scene` | Lighting moods, atmosphere, and GPU diagnostics | Renders `<Lighting />` without editing `Lighting.tsx`; added initialization note when `!scene`; separated `<Telemetry />` under `Diagnostics`. |

## Visual QA (Desktop `1280×900`, Phone `390×844` & `375×812`)

- **Before (`origin/master`):**
  - Desktop `360px` drawer: `tabsOverflow: true` (`Light & Stage` 96 px wide overflowed past the right border by 9 px).
  - `Explore` tab on desktop and phone: hidden `Fit` panel rendered visibly above `Explorer` because `.exploring .scroll { display: flex }` overrode `[hidden]`.
  - `Fit` tab: `Use Vite middleware` checkbox and label stretched to opposite edges.
- **After (`feat/studio-ui-reorganization`):**
  - All 6 tabs sit on 1 row with zero overflow (`tabsOverflow: false`, `tabsRows: 1`, `docOverflow: false`, `mainOverflow: false`) at `1280×900`, `390×844`, and `375×812`.
  - `fitVisible: false` on every tab except `AI Fit`.
  - Interactive checks verified live: `Edit in Sculpt →` activates `Sculpt`; `Browse Library` opens `Community Library` dialog; `H` toggles drawer closed and open.
  - Zero console, page, or HTTP errors across all three viewports (`errors: []` in `/tmp/telperion-gallery/studio-ui/after/metrics.json`; the earlier desktop 404 was `/api/trees` when clicking `Browse Library` against plain `vite` dev server without Cloudflare Pages Functions, resolved by stubbing `/api/trees` in the Vite-only Playwright capture harness).
  - Note on live WebGPU capture: MergeFoundry's session browser lacks a hardware WebGPU adapter, and headless Chromium Vulkan device startup failed on this workstation (`The GPU couldn't start this scene`), matching `public-library.md`'s recorded local environment behavior; UI screenshots therefore held `telperion-render*.wasm` pending (as `tests/browser/public-library.mjs` does). Hardware WebGPU rendering is reported as inconclusive; Studio UI layout and interaction passed.
  - Gallery screenshots saved for operator inspection under `/tmp/telperion-gallery/studio-ui/{before,after}/`.

## Checks

- `npm run typecheck`: passed (`tsc --noEmit`, 0 errors)
- `npm test`: passed (`40 passed (40)`, `336 passed (336)`)
- `npm run site:build`: passed (`88 modules transformed`, `dist-site` built in 1.61 s)
- `cargo test --profile ci -p telperion-core --test generation_limit_guard`: 2 passed, 0 failed, 1 ignored
- `cargo test --profile ci -p telperion-render --lib compile_size`: 2 passed, 0 failed, 1 ignored
- `telperion-heavy 8 --threads 4 -- python3 scripts/gate.py --full` (run on `9818a2974`):
  - `package` (`npm run build` + `artifact-budgets.mjs`): passed (4 s)
  - `rust-core`: 569/569 passed + `core without geometry`: 150/150 passed (4 ignored)
  - `rust-wasm`: 11/11 passed + `telperion-export`: 16/16 passed
  - `node` (`npm test` + `npm run typecheck`): passed (40 files, 336/336 tests)
  - `rust-render` (66/399 failed) & `rust-tune` (2/27 failed, `pictures` only; 25/25 CLI tests passed): failed solely on NVIDIA Vulkan driver device refusals (`the GPU device was refused on the device request: Parent device is lost`, plus `concurrent_request` driver SIGSEGV) under concurrent workstation GPU load; zero Rust files were modified in this branch.
