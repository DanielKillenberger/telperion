# Friction: `palmate-compound-and-fan-fronds`

## 2026-12-15: `npx vitest run` needs the built render module and does not say so

Doing: the brief's `npx vitest run` after `npm run build`. Five files failed with `Cannot find module './render/telperion_render.js'` and `@telperion/render/bindings`, which read like a break in the change. `npm run build` does not build `packages/render/render/`; `npm run render:build` does. Cost: about 10 minutes and one full vitest run (106 s). What would remove it: `npm test` or a vitest global setup that names the missing module and the command, or the gate's package check building it.

## 2026-12-15: the two wires moved `catalogue_identity` and the limits inventory by hand

Doing: adding two catalogue rows. Four digests in `tests/catalogue_identity.rs` and each new comparison the guard reads (`docs/generation-limits-inventory.json`, three sites, then two removed after review) are edited by hand from a failing test's output; the inventory's failure prints all 713 sites on one line (104 KB). Cost: about 15 minutes over the build. What would remove it: the guard printing only the difference, and a `TELPERION_WRITE_REFERENCE`-style switch for the identity digests.

## 2026-12-15: no browser on this machine gives a WebGPU adapter

Doing: the live harness proof for two lines in `apps/studio/trees.ts`. MergeFoundry's browser showed the no-adapter card and `RENDER_HEADLESS=1 node scripts/test-render.mjs` printed `SKIP`. Cost: about 8 minutes for an `inconclusive`. A local setup problem on the owner's machine (driver and Chromium Dawn, as `studio-remote-mcp-bridge-fixes` recorded): reported, not specced.

## 2026-12-15: the shell hook refuses a heredoc holding Rust generics

Doing: scripted edits to Rust sources. The `dcg` pre-tool hook read `Result<(Element, f64)>` inside a quoted heredoc as shell process substitution and blocked the command, twice. Cost: about 6 minutes, the edits redone one by one. A local setup problem: reported, not specced.
