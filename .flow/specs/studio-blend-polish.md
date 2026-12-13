---
id: studio-blend-polish
title: Enable Push branches in Blend mode and eliminate window.prompt on Blend to Sculpt
after: studio-two-trees-live-view
---

# Enable Push branches in Blend mode and eliminate window.prompt on Blend to Sculpt

## Context
Two real UX bugs reproduced live on `https://telperion.killenberger.com/`:

1. **Raw browser `window.prompt("Source for /traits/wood/...")` on Blend → Sculpt:**
   - Clicking **Edit in Sculpt →** from the `Blend` tab applies the interpolated blend of 2–3 built-in presets onto the Studio state. Because the blended `/traits/wood/*` values differ from the base preset, `apps/studio/fit/session.ts:148-157` trips the AI Fit wood-physiology citation guard and pops a raw Chrome `window.prompt()` listing ~15 internal `/traits/wood/...` paths (truncated mid-sentence).
2. **Push branches disabled in Blend mode:**
   - `apps/studio/GrowerDev.tsx:324` passes `exploring ? "Unavailable while blending" : ...` to `useLimbPoke(...)`, disabling the **Push branches** pill on the `Blend` tab even though Blend renders a live 3D tree on the exact same WebGPU `stageRef` with full wind and limb-contact physics.

## Requirements
- **R1 — Seamless Blend → Sculpt transfer with zero `window.prompt()`:**
  - When transferring a blended tree from `Blend` (`Explorer.tsx` **Edit in Sculpt →**) into `Sculpt`, never open `window.prompt()`. Automatically attach clean blend provenance citations for any changed `/traits/wood/*` rows (e.g., `"Blended from <Preset A> & <Preset B>..."` derived from the active Blend corners/weights) so the resulting step is cleanly attributed and never blocks the user.
  - Keep existing AI Fit / manual wood-physiology citation tests green (or, if any human manual edit triggers citation handling, ensure Blend → Sculpt specifically passes its blend provenance cleanly without touching `window.prompt`).
- **R2 — Enable Push branches on the Blend tab:**
  - Remove the `exploring ? "Unavailable while blending" :` restriction in `apps/studio/GrowerDev.tsx` so users can toggle **`Orbit` | `Push branches`** and physically push branches directly on the live blended tree whenever a tree is rendered (`ready && !refused && stats`, Whole or Bare view, not timing/growing/pair).
  - Verify pushing works cleanly across Blend weight changes (e.g., clearing active push contact cleanly if a rebuild occurs, without crashing or sticking) and does not regress Two Trees pair view or Sculpt/Trees tabs.
- **R3 — Verification & zero regressions:**
  - Add focused unit/component tests in `apps/studio/` covering:
    1. Clicking **Edit in Sculpt →** from Blend with differing `/traits/wood/*` rows succeeds without calling `window.prompt` and records blend provenance citations.
    2. `useLimbPoke` / Studio allows enabling **Push branches** on the `Blend` tab (while still blocking in `leaf` view, `pair` view, `measuring`, `growing`, or `refused`).
  - Zero Rust crate changes, zero npm package bundle changes. Run `npm test`, `npm run typecheck`, `npm run site:build`.
  - Pass cross-family **Main Codex** (`gpt-6.3-astra`) review to `SHIP` (0 open findings), confirm GitHub Actions CI green, and squash-merge to `master`.

## Owned paths
- `apps/studio/GrowerDev.tsx`
- `apps/studio/Explorer.tsx`
- `apps/studio/fit/session.ts`
- `apps/studio/*.test.ts` / `apps/studio/fit/*.test.ts`

## Decision Context
- **R1 shape.** `useFit().setParams` takes an optional `source` that cites every guarded `/traits/wood/*` row in place of the prompt. Blend's **Edit in Sculpt →** calls `transfer(explorer, setParams)` from `Explorer.tsx`, which passes the blend and its source, e.g. `Blended from Oregon white oak 25% & Norway spruce 75%` (preset names and the same rounded shares the Blend panel shows). A hand edit in Sculpt or All Traits passes no source and is still asked for one, unchanged.
- **R2 shape.** The push guard moved into `pushState({blending, view, pair, measuring, growing, built})` in `LimbPoke.tsx`, which GrowerDev calls for `useLimbPoke`'s reason and `resting` flag, with no Blend block. Blend draws the whole tree whatever the dock's view (`setView(exploring ? "whole" : view)`), so the Leaf block applies only outside Blend; otherwise a Leaf view chosen in Sculpt would still have blocked Push on Blend. A rebuild during a push (moving the blend weights) needs nothing new: `rust-stage.ts` `setTree` → `replace` → `release()` already ends the stroke and clears the contacts, the same path every Sculpt dial edit takes.
- **Pair view.** `studio-two-trees-live-view` (#210) shows the pair on the main stage and rests the brush there through `useLimbPoke`'s `resting` flag, keeping the chosen mode for the return. That stays as it was: `pushState` returns an empty reason and `resting: true` whenever a pair is asked, on every tab, Blend included.
- **Live proof: inconclusive.** The MergeFoundry session browser and headless Chromium on this machine expose no hardware WebGPU adapter (the session browser shows Studio's WebGPU card; headless Chromium with Vulkan flags returns a software adapter Studio refuses with "WebGPU needs a hardware graphics adapter"). Behaviour is proven by the unit tests below; the owner should check Blend → Push and Blend → Edit in Sculpt once on the deployed site.

## Evidence
- `npm run typecheck`: pass. `npm test`: 50 files, 459 tests passed (on b713bec65). `npm run site:build`: pass.
- New tests: `apps/studio/fit/session.test.ts` (Edit in Sculpt's `transfer` into a real Fit session commits a step citing every changed wood row to the blend source with `window.prompt` never called; a hand edit still prompts) and `apps/studio/limb-poke.test.ts` (`pushState` allows Blend in any dock view, still names Leaf, timing, growth and no-tree blocks, and rests the brush beside a pair on every tab).
- No Rust crate or `packages/` change.
- Friction: `.flow/evidence/studio-blend-polish/FRICTION.md`.

