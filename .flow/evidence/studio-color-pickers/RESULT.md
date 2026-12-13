# Result: `studio-color-pickers`

Every Red/Green/Blue numeric channel triple in Tree Studio (`apps/studio/`) is replaced by one unified color picker across Quick Sculpt (`Studio`), Catalogue (`Dials`), and Lighting (`Lighting`), with zero changes to Rust crates, wire JSON, or sibling-owned Studio layout files.

## Requirement coverage

- **R1 (Curated Quick Sculpt):** `Leaves` in `apps/studio/dials.tsx` replaces `Red tint` / `Green tint` / `Blue tint` with one `Leaf color` picker (`id="gd-/material/leafFront"`, automatically resolving `id="gd-/supernatural/material/leafFront"` when `supernatural.enabled` is true and an override channel is set). Proven by `apps/studio/studio.test.ts` and `apps/studio/color-picker.test.ts`.
- **R2 (Dynamic Catalogue Discovery):** `groupColorControls` detects all 22 sibling RGB triples across the catalogue (21 camelCase `<prefix>Red/Green/Blue` + `/supernatural/light/{red,green,blue}`), separates naming conventions (`camel` vs `segment`), checks matching `unit`, `low`, `high`, `optional`, `lowOpen`, and `zero`, and leaves `/traits/wood/rhoGreen` (`kg/m3`, `100..2000`) as an ordinary numeric dial.
- **R3 (Dynamic Scene Lighting Discovery & HDR):** `groupSceneKeys` groups `sun`, `skyZenith`, `skyHorizon` (HDR radiance `0..10`), `ground`, `groundDry` (linear reflectance `0..1`), and any future RGB scene triple, retaining HDR classification across intensity changes (`hdrIdsRef` + `sessionHdrIds`) while keeping `ground*` bounded to `[0, 1]`.
- **R4 (Linear ↔ sRGB Accuracy & Stability):** `linearToSrgb` / `srgbToLinear` implement IEC 61966-2-1 with exact 0/1 endpoints and lossless 256-byte round-trips; rendering never mutates untouched preset floats.
- **R5 (Signed Offset Triples):** Neutral-gray-centered (`#808080 = 0`) swatch + `0..1` strength slider + `±` invert control accurately represent lighten, darken, zero, and mixed-sign presets (`norway-spruce` and `oregon-white-oak` `orientation`).
- **R6 (Optional Overrides):** Optional `/supernatural/material/*` triples show an `Inherited` preview dot + `Set` button when unset and `×` Clear to reset back to `undefined`, writing/clearing all 3 channels atomically.
- **R7 (Atomic Reset, Changed Indicator, Search & Disclosure):** All catalogue and scene color pickers display one changed/reset control restoring all 3 channels atomically (`Lighting` retains its initial scene baseline across tab switches), `matchesItem` searches label, `"color"`/`"colour"`, channel names, wire paths, unit, and meaning, and `<details className="help">` shows the combined description and the 3 underlying wire paths with current linear values.
- **R8 (Real-Device Legibility):** Dedicated `apps/studio/color-picker.css` verified via headless Playwright screenshots at `1280×900` and `390×844` (zero horizontal overflow, zero console errors, comfortable swatch/hex/button targets).
- **R9 (Boundaries):** Zero changes to Rust crates, wire format, `package.json`, `CHANGELOG.md`, or sibling-owned Studio files (`GrowerDev.tsx`, `grower-dev.css`, `Explorer.tsx`, `Library.tsx`, `LookControls.tsx`, `Dock.tsx`, `Fit.tsx`).
- **R10 (Tests & Gates):** 19 tests in `apps/studio/color-picker.test.ts` + 25 tests in `apps/studio/studio.test.ts` pass.

## Verification

| Check | Outcome | Notes |
|---|---|---|
| `npm run typecheck` | Pass | `tsc --noEmit` + `npm run render:build` clean |
| `npm test` | Pass | 41/41 files, 353/353 tests (`color-picker.test.ts`: 19, `studio.test.ts`: 25) |
| `npm run site:build` | Pass | `dist-site/` built in 1.12 s |
| `cargo test --profile ci -p telperion-core --test generation_limit_guard` | Pass | 2 passed, 0 failed, 1 ignored |
| `cargo test --profile ci -p telperion-render --lib compile_size` | Pass | 2 passed, 0 failed, 1 ignored |
| `telperion-heavy 8 --threads 4 -- python3 scripts/gate.py --full` | Partial (host GPU driver) | `package`, `node` (41/41, 353/353), `rust-core` (incl. no-default-features 157/157), `rust-tune`, `rust-wasm` all passed; `rust-render` failed 6 of 1,029 tests on NVIDIA driver device refusal (`Parent device is lost`, 0 Rust files changed) |
| Live WebGPU canvas (`http://127.0.0.1:4179/`) | Inconclusive | MergeFoundry browser has no WebGPU adapter; headless Chromium hit host NVIDIA `VK_ERROR_INITIALIZATION_FAILED` |
| Headless Playwright UI QA (`1280×900` & `390×844`) | Pass | Verified Sculpt hex edit/reset, Dials reflectance/offset/`±` invert/reset, Supernatural Set/Clear, Search (`rhoGreen` numeric), Lighting Golden Hour + reset across tab switch; 0 console errors, 0 horizontal overflow; 8 raw PNGs inspected in `.flow/evidence/studio-color-pickers/raw/` (gitignored) |

## Review

Independent cross-family Codex review (`openai/gpt-6.3-astra`) completed in 2 rounds to `SHIP` with 0 open findings:

- Round 1 (`82dfda34cbeb0984f4e096d72a722ffb79543d68`): `NEEDS_WORK` — S1 (add `changed`/`onReset` to `SceneColorPicker` with retained scene baseline), S2 (separate camelCase vs nested-segment grouping keys and reject `lowOpen`/mismatched `zero`), S3 (preserve HDR classification for dynamically discovered scene triples when intensity drops below 1). All 3 fixed in `e3b722546ffc7c2f2d621099a2cd2cf73f09d592`.
- Round 2 (`e3b722546ffc7c2f2d621099a2cd2cf73f09d592`): `SHIP` — S1, S2, S3 resolved; 0 open findings.
