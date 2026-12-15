# Friction: `palmate-compound-and-fan-fronds`

## 2026-12-15: `npx vitest run` needs the built render module and does not say so

Doing: the brief's `npx vitest run` after `npm run build`. Five files failed with `Cannot find module './render/telperion_render.js'` and `@telperion/render/bindings`, which read like a break in the change. `npm run build` does not build `packages/render/render/`; `npm run render:build` does. Cost: about 10 minutes and one full vitest run (106 s). What would remove it: `npm test` or a vitest global setup that names the missing module and the command, or the gate's package check building it.

## 2026-12-15: the two wires moved `catalogue_identity` and the limits inventory by hand

Doing: adding two catalogue rows. Four digests in `tests/catalogue_identity.rs` and each new comparison the guard reads (`docs/generation-limits-inventory.json`, three sites, then two removed after review) are edited by hand from a failing test's output; the inventory's failure prints all 713 sites on one line (104 KB). Cost: about 15 minutes over the build. What would remove it: the guard printing only the difference, and a `TELPERION_WRITE_REFERENCE`-style switch for the identity digests.

## 2026-12-15: no browser on this machine gives a WebGPU adapter

Doing: the live harness proof for two lines in `apps/studio/trees.ts`. MergeFoundry's browser showed the no-adapter card and `RENDER_HEADLESS=1 node scripts/test-render.mjs` printed `SKIP`. Cost: about 8 minutes for an `inconclusive`. A local setup problem on the owner's machine (driver and Chromium Dawn, as `studio-remote-mcp-bridge-fixes` recorded): reported, not specced.

## 2026-12-15: the shell hook refuses a heredoc holding Rust generics

Doing: scripted edits to Rust sources. The `dcg` pre-tool hook read `Result<(Element, f64)>` inside a quoted heredoc as shell process substitution and blocked the command, twice. Cost: about 6 minutes, the edits redone one by one. A local setup problem: reported, not specced.

## 2026-12-15: the gate cannot pass on master, and says so only after a full run

Doing: the closing `--full` gate. Five `telperion-render` GPU tests fail on master by itself (four already at `23fc7cd78`, one since #243); CI does not run them, so nothing had flagged them. The gate then reruns its failed set first and never reaches the suites, so the merged head's suites had to be run by hand with the gate's nextest profile. Proving the failures were the base's took two exports and builds; the first master run shared the base export's target directory and reused its binaries, the trap AGENTS.md names, and had to be repeated. Cost: about 45 minutes. What would remove it: master's GPU tests green, or run somewhere before merge; and a gate line that names failures already present on the base.

## 2026-12-15: the drawn rachis reached four call sites one review round at a time

Doing: the visual QA round's drawn rachis (R13). Review rounds 5, 6 and 7 each found the same rule missing at one more place that copies a leaf: the element's coarse levels, the dense spray's fine copies, then its middle copies, and the plan's reach twice. Each round cost a fix, a red/green test, a clean render of all 25 stills and a review turn, about 25 minutes apiece, 75 in all. What would remove it: one function that copies a leaf for a spray, used by the fine, middle and grouped builders, so a rule about a copy's first vertex has one home; and the plan's reach measured from the built element instead of estimated beside it.

## 2026-12-15: the blade's mesh is wider than the blade that is drawn

Doing: the leaflet stalk's length (R14), first measured from the blade's vertices. A toothed or lobed blade's mesh is a carrier widened past the outline the shader cuts, so the stalk came out two pixels long and the stills still showed thirteen pieces. Cost: one build and probe render, about 12 minutes. What would remove it: a line on `AnatomyGeometry` or in `docs/pipeline.md` saying the drawn margin is `outline::half_width` at cover 0 and the vertices are its carrier.
