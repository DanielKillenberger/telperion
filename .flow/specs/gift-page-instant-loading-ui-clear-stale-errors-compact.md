---
id: gift-page-instant-loading-ui-clear-stale-errors-compact
title: Gift page instant loading UI, clear stale errors, compact phone UX, 100-turn limit, and phone visual QA
---

## Goal

Polish `/gift/<token>` UX based on live phone testing, raise the gift design turn limit to 100, and run thorough visual QA especially on phone viewports:
1. Eliminate the blank 5–19 second wait during WebGPU shader warm-up with immediate progressive UI and an animated loading indicator.
2. Clear stale connection error messages (such as `"No tree designer is available. Try again later."`) immediately when connecting or starting a new design turn.
3. Make the phone (`< 900px`) input card dramatically more compact so the 3D tree remains the hero of the screen instead of being covered by stacked controls.
4. Raise the gift design turn cap (`MAX_TURNS` in `library/gifts.ts`) from `15` to `100`.

## Measured & Observed Issues
- **Slow blank load:** Network assets + `/api/gifts/<token>` + `telperion-render.wasm` download in ~0.86s, while `Stage.open(canvas)` (`WebRenderer.create(canvas)`) takes ~4.5s warm / 9–19s cold. `apps/gift/gift.tsx` currently waits sequentially (`loadGift` then `Stage.open`) and renders nothing until `Stage.open` completes.
- **Stale error banner:** In `apps/gift/gift.tsx`, connection errors (`setReply("No tree designer is available. Try again later.")`) share the same `reply` state as designer replies and are NOT cleared when starting a new turn or succeeding in `connect()`, leaving `"No tree designer is available"` visible even after connecting.
- **Oversized mobile UI:** On phones (`< 900px`), `.gift-card` takes up to `56vh` with `18px` padding, tall header + hint, and 4 multi-line stacked `.gift-chips` buttons, covering most of the live 3D tree.
- **Low turn cap:** `MAX_TURNS = 15` in `library/gifts.ts` is too tight when interactively iterating with Astra 6.3; raise it to `100`.

## Scope & Requirements

### 1. Parallel Startup + Immediate Progressive UI + Loading Indicator (`apps/gift/gift.tsx`, `apps/gift/gift.css`)
- Start `loadGift(token)` and `Stage.open(canvasRef.current!)` in **parallel** on mount (skipping `Stage.open` only when `webGpuIssue(null)` already reports WebGPU missing). Dispose cleanly on unmount or gift-load error so no renderer leaks.
- Before `loadGift(token)` resolves: show a centered glass loading indicator (`"Opening your gift…"` with a smooth CSS spinner/pulse respecting `@media (prefers-reduced-motion: reduce)`).
- As soon as `loadGift(token)` resolves while `gpu === undefined` (WebGPU shaders still compiling):
  - Immediately render the step bar and card (`DesignStep` for unused/draft, `Certificate` for planted) instead of a blank screen.
  - Show an animated loading indicator pill in `.gift-busy` (`"Preparing 3D forest…"`) while WebGPU compiles in the background.
  - Let the recipient read and type in the prompt box while WebGPU warms up; disable `Grow` / starter chips (with clear loading state) until `stageRef.current` is ready, and never crash if `Stage.open()` is pending or fails (transitioning cleanly to `<WebGpuCard />` on GPU error).
- Show the same crisp animated spinner inside `.gift-busy` during active turns (`Connecting…`, `Listening…`, MCP status updates, `Growing… year X of Y`, `Saving…`, `Planting…`).

### 2. Clear Stale Errors Immediately (`apps/gift/gift.tsx`)
- Separate transient error/notice state from designer `reply` (or explicitly clear any error state at the start of `design()` and whenever `connect()` succeeds).
- Specifically: once `connect()` succeeds or a new `design()` turn starts, any prior `"No tree designer is available. Try again later."` / `"Designer disconnected…"` error message disappears immediately — it must never remain visible after connecting.
- Style error notices distinctly (`.gift-problem`) from real designer replies (`.gift-reply`).

### 3. Compact Phone-First UI (`apps/gift/gift.tsx`, `apps/gift/gift.css`)
- On narrow viewports (`< 900px`), minimize `.gift-card` height so the 3D tree gets ~70%+ of the viewport:
  - Tighter card padding (`10–12px`) and tighter vertical gaps, compact `16–17px` heading (and hide verbose hint copy once a tree exists so only the compact reply + prompt + turns/Next bar remain).
  - Render `.gift-chips` on mobile as a single compact horizontal scrollable strip (`flex-wrap: nowrap; overflow-x: auto; scrollbar-width: none; -webkit-overflow-scrolling: touch;`) with concise single-line pill styling (`white-space: nowrap`) instead of 4 stacked wrapped rows.
  - Keep `.gift-steps` slim and ensure `.gift-busy` never overlaps `.gift-steps` or the card on short phone viewports (`375×667`).
  - Add a clean compact minimize/expand toggle on mobile once a tree is grown so the recipient can collapse the panel down to a slim bottom bar to orbit/admire their tree nearly full-screen, and tap to expand when tweaking.
  - Ensure `FaceStep` and `PlantStep` bottom sheets on phones stay compact enough that the carved trunk remains clearly visible above the controls.
  - Keep desktop (`>= 900px`) floating right-hand panel clean and readable.

### 4. Raise Design Turn Limit to 100 (`library/gifts.ts`, `tests/gifts.test.ts`)
- Raise `MAX_TURNS` in `library/gifts.ts` from `15` to `100` (keep atomic `design_turns < MAX_TURNS` enforcement and `429` refusal on turn 101).
- Update `tests/gifts.test.ts` (and any docs/comments mentioning 15 turns) to test and reflect the 100-turn limit.

### 5. Mandatory Visual QA Gate — Especially Phone UX
- Capture real WebGPU Chromium screenshots on **phone (`390×844` iPhone & `375×667` compact SE)** and **desktop (`1280×800`)** across all key states:
  1. Initial warm-up (`"Preparing 3D forest…"` loading indicator + early interactive card before WebGPU settles),
  2. Ready empty meadow on phone (verifying single-row scrollable chips & compact card height),
  3. Reconnect/retry after a forced `503 No tree designer is available` error (verifying the stale error disappears immediately on reconnect/active turn with animated spinner),
  4. Tree grown on phone — both expanded compact card AND minimized/collapsed bar showing the 3D tree hero unobstructed,
  5. Face carving step on phone showing trunk clearly visible above controls.
- Open and visually inspect EVERY captured screenshot directly (never judge from DOM metrics alone), iterate on CSS/layout until phone UX looks crisp, balanced, and unobstructed, and save final visual QA stills/sheets in `.flow/evidence/<spec>/` for the operator to inspect.

## Acceptance Criteria
1. `loadGift(token)` and `Stage.open(canvas)` run in parallel on mount with leak-free unmount/error cleanup.
2. Opening `/gift/<token>` shows immediate visible loading feedback (no blank dark screen), renders the card as soon as `/api/gifts/<token>` responds while WebGPU compiles with an animated `"Preparing 3D forest…"` indicator, and shows the animated spinner during active designer/MCP/growth turns.
3. Reconnecting or submitting a prompt after a prior `"No tree designer is available…"` or disconnect error clears that stale error immediately — it never stays visible once connected.
4. On phone viewports (`390×844` and `375×667`), the design input card stays compact (single-row horizontally scrollable starter chips, compact padding/header, collapsible once a tree exists, leaving the majority of the viewport unobstructed for the 3D tree).
5. `MAX_TURNS` is `100` in `library/gifts.ts`, enforced atomically in D1, and verified in `tests/gifts.test.ts`.
6. Focused unit/component tests cover parallel startup/early render, animated loading indicator, stale error clearing on reconnect/retry, mobile collapse toggle, and cleanup on unmount.
7. Live browser harness visual QA proof on `/gift/<token>` captures and inspects phone (`390×844`, `375×667`) + desktop (`1280×800`) screenshots across loading, stale-error-cleared, grown expanded/collapsed, and face-step states, saving final stills in `.flow/evidence/<spec>/` (per `AGENTS.md`).
8. Cross-family review (`gemini-4-neon` on Piniburger) passes with 0 open findings, GitHub CI is green, and PR is opened (do not merge without explicit consent).

## Decision Context

The [live proof](../evidence/gift-page-instant-loading-ui-clear-stale-errors-compact/RESULT.md) uses a local gift and controlled API responses with the real NVIDIA renderer. The short phone labels send the same full starter prompts. Only phones offer collapse. The desktop panel stays expanded. No renderer or growth changes.

The operator selected Main Codex Astra 6.3 for implementation and Gemini 4 Neon on 2nd for review, superseding the account named in criterion 8.

## Friction

The first photo selection triggered a Vite reload while it optimized MediaPipe, costing a 30 s timeout. Warming that local server before capture resolved it. No product change needed.

## Operator addendum · Save without public planting

9. Show that the draft is saved. Let the recipient choose public valley planting (default) or an unlisted Studio link only. Both choices permanently lock the tree and face. Confirmation describes who can see the result.
10. Migration 0003 adds checked in_landscape with default 1. The plant request accepts optional boolean inLandscape. False excludes the saved tree from the valley feed and both valley URLs. The ID endpoint and certificate retain the Studio link, carving and snapshot. Hide the valley clue and link for unlisted saves.
11. Exercise both paths with API tests. Inspect the final choice and unlisted certificate on both phones and desktop.
