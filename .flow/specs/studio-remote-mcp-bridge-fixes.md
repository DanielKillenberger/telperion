---
id: studio-remote-mcp-bridge-fixes
title: "Fix live WebGPU capture, connection handoff, and fit diagnostics on the Remote MCP bridge"
after: studio-remote-mcp-bridge
---

## Goal & Context

The first live end-to-end field test of the hosted Remote MCP bridge (`bd4f37652`, PR #208) against `https://telperion.killenberger.com/` and `https://telperion-mcp.daniel-killenberger.workers.dev/mcp` uncovered two blocking defects and three workflow/diagnostic rough edges (recorded in `/home/daniel/Projects/telperion-mcp-report/.flow/evidence/studio-remote-mcp-bridge/FIT-REPORT.md`, 13 Dec 2026):

1. **Blank transparent screenshots (`RGBA(0,0,0,0)`):** Every live `capture_view` and post-edit screenshot returned a 1024×824 single-color transparent WebP (`RGBA(0,0,0,0)`), blocking visual species fitting completely.
2. **Over-eager connection handoff & missing connected UI:** Pasting Studio's copied setup prompt caused the AI to immediately edit the open tree and open Publish without waiting for a user goal, while Studio stayed on **"Waiting for AI…"** with the session code exposed even after the AI connected.
3. **Workflow clarity & flowering diagnostics:** `publish_to_library` reported `ready_to_publish` even with missing required fields; `select_preset` silently carried over prior species metadata without reporting the new age/seed; `tree.name` hid the user's draft name; and `get_studio_state` / `metrics` surfaced no floret count or flowering readiness, leaving agents blind when fitting flowering species like Yoshino cherry.

**Owner requirements (Daniel, 13 Dec 2026):**
- On pasting Studio's setup prompt, the AI must **connect, confirm the live session, and wait** for the user's task in a separate message (no edits, camera moves, captures, or publish preview).
- Once the AI connects (first successful tool call, e.g. `get_studio_state`), Studio must **visibly confirm the connection (`AI connected`) and hide the session code** (and copy/setup controls containing it).
- `capture_view` must return the actual live WebGPU frame pixels (verified by decoding the real MCP `image` payload on hardware WebGPU) and refuse blank frames with a named error rather than returning transparent images.

## Design & Architecture

Every root cause below was verified directly against `origin/master` at `bd4f37652`:

### 1. Synchronous WebGPU Swapchain Capture + Non-Blank Pixel Guard

**Verified root cause:**
- `crates/telperion-render/src/web.rs:153` renders to a WebGPU `GPUCanvasContext` swapchain (`get_current_texture()` → `queue.present(frame)`), driven on demand inside `requestAnimationFrame` by `packages/render/rust-stage.ts:101-113`.
- Per the WebGPU specification, a swapchain texture is cleared to transparent black `RGBA(0,0,0,0)` after compositor presentation.
- `apps/studio/fit/session.ts:183-187` awaits a *subsequent* `requestAnimationFrame` after build completion and then invokes `encode(canvas)` (`apps/studio/fit/mcp-client.ts:57-70`), calling `ctx2d.drawImage(canvas, ...)` on an already-presented, cleared swapchain. Because a 1024×824 all-zero WebP compresses well under `SCREENSHOT_MAX`, `encode()` silently returns a blank transparent image.

**Fix:**
1. **`crates/telperion-render/src/web.rs` & `packages/render/render.ts`:**
   - Expose `WebRenderer::request_redraw(&self)` (calls `live.redraw.ask()` so the next `frame()` is guaranteed to draw even on a calm, idle canvas).
   - Wire `Renderer.requestRedraw(): void` in `packages/render/render.ts`.
2. **`packages/render/rust-stage.ts`:**
   - Add `Stage.capture<T>(read: (canvas: HTMLCanvasElement) => T): Promise<T>` (rejecting cleanly on disposal or render error).
   - `stage.capture(read)` calls `renderer.requestRedraw()`, schedules a `requestAnimationFrame` `tick()`, and **synchronously inside `tick()` immediately after `renderer.frame()` draws that frame** (before returning to the browser compositor so the swapchain texture is still populated), invokes `read(canvas)` and resolves the promise.
   - If the renderer is currently in a timing session or `frame()` did not draw (e.g., hidden/occluded surface), reject with a named `capture-unavailable` error.
3. **`apps/studio/fit/session.ts` & `apps/studio/fit/mcp-client.ts`:**
   - Route `tools.capture(encode)` through `stage.capture(encode)` (waiting for the expected build commit first, then performing the synchronized redraw-and-copy). Keep a clean fallback for unit tests using a fake stage without WebGPU.
   - In `encode(canvas)`, read pixels from the scaled 2D copy (`getImageData`) and verify:
     - at least one pixel has non-zero alpha (`maxAlpha > 0`), AND
     - the frame contains more than one distinct RGBA value (rejecting solid-black or fully transparent cleared frames).
   - If blank, throw `Error("capture-blank")` with hint in `HINTS`: `"The captured frame was empty; keep Tree Studio visible in the foreground and retry capture_view only."`
   - Preserve `answer()` semantics when an edit already committed (`apply_patch`, `select_preset`, `set_tree_basics`, `revert_to_step`) and only the follow-up capture fails: return `ok: true` with the committed `step`, `metrics`, and `screenshot: "unavailable: capture-blank. ... Retry capture_view only."` so the agent never re-applies a committed edit.

### 2. Connection Handoff & Studio Connected State

**Verified root causes:**
- `apps/studio/fit/mcp-client.ts:44-54` (`prompt()`) opens with `"Help me fit a tree in Telperion Tree Studio and publish it..."` and enumerates `apply_patch` and `publish_to_library`, reading as an immediate instruction.
- `workers/mcp/src/tools.ts:7-12` (`INSTRUCTIONS`) lists steps 1–5 as an unconditional sequence.
- `apps/studio/fit/mcp-client.ts:149-165` returns status to `{ kind: "waiting" }` after every read tool (`get_studio_state`), and `apps/studio/fit/Live.tsx:127-149` keeps the session code, Copy buttons, and setup guide visible for the entire session lifetime.

**Fix:**
1. **`apps/studio/fit/mcp-client.ts` (`prompt()`):**
   - Replace the default copied prompt with the exact connect-and-wait handoff:
     ```text
     Connect to Telperion Tree Studio using the MCP server at <url>.
     Add it if needed. My live session code is <session_code>.
     Use get_studio_state to verify the connection, confirm you’re connected, then wait for my next message. Leave Studio unchanged.
     ```
   - If the user already typed research notes in the Specimen box, append them only under a clear `"Saved research notes (for when I ask to fit):"` heading rather than turning connection into an immediate edit.
2. **`workers/mcp/src/tools.ts` (`INSTRUCTIONS`):**
   - State explicitly at the top: when the user sends a connection/setup message without a fitting request, call **only `get_studio_state`** to verify the session code, confirm you are connected in one short sentence, and **wait** — make no edits, camera moves, captures, preset changes, or publish previews.
   - Make the 5-step fitting workflow explicitly conditional on a subsequent user request, clarifying:
     - Keep the currently open tree unless the user asks for a different species or base; `select_preset` replaces the live tree (resetting edits, age, and seed to that preset's defaults), while `revert_to_step` can always return to any prior step.
     - Naming a specimen via `set_tree_metadata` sets its Public Library draft metadata (it does not add a built-in official preset); ask for author/licence only when the user wants to publish.
     - Explain flowering prerequisites (see Section 4).
3. **Studio connected state (`apps/studio/fit/mcp-client.ts` & `apps/studio/fit/Live.tsx`):**
   - Add `{ kind: "connected" }` to `Status` and latch `joined = true` inside `connect()` on the **first successful MCP call** (including any read such as `get_studio_state`).
   - Before `joined`: show **"Waiting for AI…"** alongside the session code, MCP URL, Copy prompt button, and "How to add the MCP URL" guide.
   - Once `joined`:
     - Show **"AI connected"** when idle (returning to `{ kind: "connected" }` after reads and showing `"AI inspecting tree…"` / `"AI editing tree…"` / `"Applied Step N"` during/after work — never reverting to `"waiting"`).
     - **Hide** the session code, its Copy button, the MCP URL copy row, the Copy prompt button, and the setup guide so the active card stays calm and never exposes the live code unnecessarily. Keep **Disconnect** (and Reconnect / Start new session if offline/expired) visible.
   - On disconnect, expiry, or starting a fresh session: reset `joined = false`; a fresh session shows its new code until verified.

### 3. Publish Preview, Preset Switching & Draft Identity Clarity

**Verified root causes:**
- `apps/studio/fit/mcp-tools.ts:201-206` returns `status: "ready_to_publish"` whenever `confirm !== true`, even when `missing_fields` contains `common_name`, `author`, or `licence`.
- `apps/studio/fit/mcp-tools.ts:250-256` (`select_preset`) neither returns the new `age`/`seed` nor warns when prior draft metadata/research carried over.
- `apps/studio/fit/mcp-tools.ts:91-95` (`state()`) does not distinguish `draft_name` (`draft.common_name`) from `base_preset`.

**Fix:**
- **`publish_to_library`:**
  - When `confirm !== true` and `gaps.length > 0`, return `status: "incomplete_draft"` (never `"ready_to_publish"`) with `missing_fields`, `payload_summary`, and a message telling the agent which fields are missing before publishing (and do not pop open the Publish dialog on an incomplete dry-run unless `missing_fields` is empty or `host.human` is true with all fields ready).
  - Return `status: "ready_to_publish"` only when `gaps.length === 0` and `confirm !== true`.
- **`select_preset`:**
  - Return `{ step, tree, age, seed, metrics, carried_over_draft: { has_metadata, has_research, sources_count } }` so the caller immediately sees the preset's resulting age/seed and whether prior draft metadata/research is still attached.
- **`get_studio_state` & Studio header:**
  - In `state().tree`, clearly report `{ draft_name: draft.common_name || null, base_preset: tree?.id ?? null, base_name: params.library?.name ?? tree?.name ?? "Custom tree", changed_rows: count, ... }` alongside `edited` (preserving backward-compatible fields where safe).
  - In `GrowerDev.tsx`, if the active Specimen draft has a `common_name`, display it cleanly in the header badge (e.g. `Yoshino cherry · from European beech` or `Yoshino cherry`) so the user sees their named specimen immediately.

### 4. Flowering Diagnostics & Metrics

**Verified root cause:**
- `crates/telperion-render/src/submit.rs:19-22` (`Submitted`) only carries `foliage_instances` and `bounds`. Agents fitting flowering trees (e.g., Yoshino cherry) cannot see rendered floret count, whether flowering is enabled/dormant, or which dials activate blossoms.

**Fix:**
- Extend `Submitted` in `crates/telperion-render/src/submit.rs` and `crates/telperion-render/src/web.rs::submitted_json` (plus `packages/render/render.ts`) with `floret_instances: usize` (`floretInstances: number`), read directly from the submitted mesh's bloom/floret instances (zero extra generation work).
- Surface `floret_instances` and a compact `flowering` status object inside `get_studio_state` and `capture_view` metrics (reporting `enabled`, `floret_instances`, and the active flowering control paths/dormancy hint when `floret_instances === 0`).
- Document flowering activation clearly in `workers/mcp/src/tools.ts` (`INSTRUCTIONS` and `get_dials` `flowers` group description) so agents know how flowering is enabled and how to inspect flowers cleanly.

## Acceptance Criteria

- **R1 — Non-blank live WebGPU `capture_view`.** On real hardware WebGPU (RTX 3080 via Playwright Chromium with GL compositing + Vulkan WebGPU), drive the live Studio tab through the local `wrangler dev` MCP relay:
  1. Start on European beech (age 40, seed 1), call `get_studio_state`, then `capture_view({ view: "whole", camera: "front" })`. Decode the actual MCP `image` base64 payload (not a Playwright page screenshot) and assert non-zero alpha (`maxAlpha > 0`), multiple distinct colors, and visible tree + sky + ground on visual inspection.
  2. Wait idle (calm, 0 rAF running) and call `capture_view` again; assert the decoded image is still non-blank and matches the live tree.
  3. Call `capture_view({ view: "bare", camera: "side" })` and assert the decoded image differs substantially from `whole/front` and visibly shows the bare side view.
  4. Apply a visible edit (`/traits/form/crownClearFrac` 0.26 → 0.17), assert the returned edit screenshot is non-blank and differs from step 0, revert to step 0, and capture a flowering tree close-up (e.g. Telperion/Laurelin or a flowering beech) confirming visible blossoms and `floret_instances > 0`.
  5. Unit test `encode(canvas)` rejecting all-transparent `RGBA(0,0,0,0)` and single-color blank canvases with `capture-blank`, and test that a committed edit whose capture throws `capture-blank` still returns `ok: true` with `step` + `metrics` + `screenshot: "unavailable: ..."` (without rolling back or re-applying).
- **R2 — Connect-and-wait handoff.** Studio's copied prompt matches the concise connect-and-wait contract (no immediate fit/publish imperative). `workers/mcp/src/tools.ts::INSTRUCTIONS` explicitly instructs clients to verify with `get_studio_state`, confirm connected, and wait on connection-only messages without mutating Studio.
- **R3 — Studio confirms connection and hides the code.**
  - Opening a session shows **"Waiting for AI…"** and the session code + copy controls.
  - After the first successful `get_studio_state` (no edit or capture required), Studio transitions to **"AI connected"** and hides the session code, its Copy button, the MCP URL copy box, and the Copy prompt button while keeping **Disconnect** visible.
  - After subsequent reads or idle time, the connected state persists and the code stays hidden.
  - Disconnecting or expiring clears the connected state; starting a fresh session displays its new code until verified.
  - Verified in both Vitest and desktop (`1280×900`) + phone (`390×844`) Playwright screenshots (individually inspected).
- **R4 — Honest publish preview, preset carryover & draft naming.**
  - `publish_to_library` without `confirm` returns `status: "incomplete_draft"` when `missing_fields` is non-empty and `status: "ready_to_publish"` only when all required fields & citations are present.
  - `select_preset` returns resulting `age`, `seed`, and `carried_over_draft` summary.
  - `get_studio_state` distinguishes `draft_name` vs `base_preset`, and Studio's header displays a set `draft_name`.
- **R5 — Flowering metrics.** `Submitted` carries `floretInstances` from Rust through Wasm to Studio; `get_studio_state` and `capture_view` report `floret_instances` and flowering status/hints accurately (0 on non-flowering trees, >0 on flowering trees).
- **R6 — Verification & budgets.** `npm run render:build`, `npm run typecheck`, `npm test`, `npm run site:build`, `wrangler deploy --dry-run`, `cargo test --profile ci -p telperion-render --lib`, both guards (`generation_limit_guard`, `compile_size`), `node scripts/artifact-budgets.mjs`, cross-family review to `SHIP` (0 open findings), and GitHub Actions CI all pass. Keep npm `dist/` artifact ceilings unchanged.

## Boundaries

- **In scope:** Synchronous WebGPU canvas capture on `WebRenderer`/`Stage`, non-blank pixel guard, `floret_instances` on `Submitted`, MCP prompt/instructions & connected UI hiding session code, honest `publish_to_library` preview status, `select_preset` carryover reporting, draft name display, and real hardware WebGPU MCP decode proof.
- **Out of scope:** New botanical flowering/phenology laws, creating private/official presets via MCP, bypassing Turnstile, or touching `package.json` version / `CHANGELOG.md`.

## Verification Commands

```bash
cargo test --profile ci -p telperion-render --lib
cargo test --profile ci -p telperion-core --test generation_limit_guard
cargo test --profile ci -p telperion-render --lib compile_size
npm run render:build
npm run typecheck
npm test
npm run site:build
npx wrangler deploy --dry-run -c workers/mcp/wrangler.mcp.toml
node scripts/artifact-budgets.mjs
```

Live hardware WebGPU MCP capture proof (`qa-live.mjs`) against `wrangler dev` + Vite dev server, decoding the actual MCP `image` payloads and saving inspected desktop/phone + decoded MCP stills under `/tmp/telperion-gallery/remote-mcp-fixes/`.

## Decision Context

- **2026-12-13 (Host ruling on R1 / Review S4):** Accepted the live RTX 3080 Playwright Firefox (`wgpu-core`) hardware WebGPU MCP capture proof + explicit `inconclusive` status for headless Chromium on this host. Headless Chromium fails `GPUAdapter.requestDevice()` on this host because NVIDIA driver `620.85.02` GSP firmware rejects Chromium Dawn's `vkCreateDevice` with `OperationError: vkCreateDevice failed with VK_ERROR_INITIALIZATION_FAILED` (`NVRM: GPU0 nvAssertOkFailedNoLog: Assertion failed: State in use [NV_ERR_STATE_IN_USE]`, identical to merged PR #209 `.flow/evidence/studio-limb-contact-poke/RESULT.md:38`). The host personally inspected the decoded RTX 3080 MCP WebP payloads (`mcp-1-whole-front.webp`, `mcp-3-bare-side.webp`, `mcp-5-flowering-closeup.webp`) and desktop/phone Studio UI screenshots (`ui-desktop-waiting.png`, `ui-desktop-connected.png`, `ui-phone-connected.png`) in `/tmp/telperion-gallery/remote-mcp-fixes/` and confirmed them crisp and non-blank; Chromium-specific headless WebGPU verification remains recorded transparently as `inconclusive` in `.flow/evidence/studio-remote-mcp-bridge-fixes/RESULT.md` and under `## Open` in the PR body.
