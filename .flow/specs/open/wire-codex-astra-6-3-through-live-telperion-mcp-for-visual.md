---
id: wire-codex-astra-6-3-through-live-telperion-mcp-for-visual
title: Wire Codex Astra 6.3 through live Telperion MCP for visual gift tree design
---

## Goal

Upgrade the `/gift/<token>` tree designer from the offline keyword stub (`library/gift-words.ts`) to a real **Codex (`gpt-6.3-astra`)** visual agent running on the host machine (`omarchy`) and connected live to the recipient's browser via **Telperion's hosted MCP relay (`telperion-mcp`)**, so Astra can see the rendered WebGPU tree (`capture_view`), explore the full non-physiology botanical parameter space (`search_parameters`, `select_preset`, `set_tree_basics`, `apply_patch`, `revert_to_step`), iterate live in front of the recipient's eyes, and persist the exact sculpted tree to the gift draft, unlisted Tree Studio route (`/tree/gift/<id>`), and `/landscape`.

## Architecture & Scope

### 1. Live MCP Bridge on `/gift/<token>` (`apps/gift/`)
- Reuse `apps/studio/fit/mcp-client.ts` (`mcpUrl`, `startSession`, WebSocket relay, `encode`) and `apps/studio/fit/mcp-tools.ts` (`run`, `Host`, `STEPS`) with a focused gift adapter (`apps/gift/gift-mcp.ts`) backed by `apps/gift/gift-stage.ts`.
- When a recipient connects a live `chnl` design session in Step 1 (`Design`), open a hosted MCP session against `mcpUrl(import.meta.env.VITE_TELPERION_MCP_URL, location.origin, location.hostname)` and maintain it across design turns (reconnecting if expired/dropped before a turn, and closing cleanly on unmount or when moving past Step 1 / planting).
- Include `mcp: { url, sessionCode }` strictly inside the PQ E2EE `gift_design_request` payload sent over `chnl.dev` (never sent to `platform.chnl.dev`, never stored in D1, never placed in URLs or logs).
- Surface live tool status in `.gift-busy` as Astra works (e.g., inspecting the tree, selecting a species, adjusting parameters, taking a visual check) so the recipient watches their tree evolve live in real time.
- **Gift MCP `Host` capabilities & guardrails:**
  - **Allow:** `get_studio_state`, `list_presets`, `get_parameters`, `search_parameters`, `get_timeline`, `select_preset`, `set_tree_basics` (clamping `age` to `AGE_RANGE` `[12, 60]` and allowing `seed`), `apply_patch` (all non-`/traits/wood/*` catalogue rows admitted by `library/gift-rows.ts`), `revert_to_step`, `set_view` (`whole`/`bare`/`leaf`), `set_camera`, `set_scene`, `capture_view` (capturing the live WebGPU canvas from `Stage` via `encode`!).
  - **Refuse:** `publish_to_library`, `get_publish_payload`, `add_research`, `remove_research`, `set_tree_metadata`, and any `/traits/wood/*` row (wood physiology moves only with cited sources per `AGENTS.md`).
  - **Exact state persistence:** After Astra completes a turn and sends `gift_design_update`, reconcile the live MCP session's final edited state (`species`, `age`, `seed`, and all changed non-`/traits/wood/*` rows relative to the species preset) so `POST /api/gifts/<token>/draft` persists the exact tree Astra visually verified, even when Astra changed parameters across multiple MCP steps. Fall back cleanly to `answer.design` when MCP was not mutated (e.g., `local_dev` offline mode).
- Increase `apps/gift/chnl-client.ts` turn timeout from `90_000` ms to `240_000` ms so multi-step visual `capture_view` + `apply_patch` iterations never time out prematurely.

### 2. Full Non-Physiology Botanical Parameter Space for Gift Drafts (`library/gift-rows.ts`, `library/gifts.ts`)
- Expand `DESIGN_ROWS` in `library/gift-rows.ts` from the 28-row subset to every non-`/traits/wood/` parameter in `PARAMETERS` (preserving each parameter's catalogue `[low, high]` bounds, `admit` checks, `AGE_RANGE = [12, 60]`, and `validateFamily()`, while keeping all `/traits/wood/*` rows strictly excluded).
- Allow `Design.seed` (optional finite `u32` integer) in `library/gift-rows.ts` / `library/gifts.ts` so `set_tree_basics({ seed })` via MCP persists the exact specimen Astra visually verified (while preserving `newSpecimen` step behavior when `seed` is omitted).
- Raise `LIMITS.json` in `library/gifts.ts` from `4 * 1024` to `16 * 1024` so rich multi-row MCP designs never hit 413 while staying tightly bounded.

### 3. Codex + MCP Turn Handler (`scripts/gift-turn-handler.mjs`)
- Upgrade `scripts/gift-turn-handler.mjs` so default production mode invokes local `codex exec` on the runner host (`GIFT_CODEX_BIN`, default `codex`; `GIFT_CODEX_MODEL`, default `gpt-6.3-astra`), keeping `GIFT_DESIGNER_MODE=offline` available for deterministic offline unit tests and explicit opt-in fallback.
- **Strict security boundaries for Codex invocation:**
  - Validate `request.mcp?.url` against a strict origin+path allowlist: `https://telperion-mcp.daniel-killenberger.workers.dev/mcp` and `https://telperion.killenberger.com/mcp` (plus `GIFT_ALLOWED_MCP_URLS` override if configured, and `http://127.0.0.1:<port>/mcp` / `http://localhost:<port>/mcp` ONLY when `ALLOW_LOCAL_MCP=1`). Reject non-allowlisted URLs, credentials, query strings, fragments, or TOML/control characters fail-closed BEFORE spawning Codex.
  - Validate `request.mcp?.sessionCode` strictly against `/^[0-9A-Z]{4}-[0-9A-Z]{4}$/`.
  - Spawn `codex exec` with `--model <model>`, `--sandbox read-only`, `--ephemeral`, `--skip-git-repo-check`, `--output-schema <temp-schema.json>`, `--output-last-message <temp-out.json>`, and `-c` MCP server config for `telperion` pointing strictly to the validated `mcp.url` (verify exact supported `codex exec` CLI flags against the installed `codex --help` / `codex exec --help`).
  - Run Codex in a fresh empty `mkdtempSync` working directory (never the repo checkout), clean up temp files in `finally`, and pass a minimal allowlisted environment (NEVER forwarding `RUNNER_TOKEN`, `ADMIN_TOKEN`, `CHNL_PLATFORM_TOKEN`, or unrelated host secrets).
  - Include recent non-secret conversation turns from `context.history` (bounded) and the recipient's `words` + `session_code` in the prompt, instructing Astra to:
    1. Inspect `get_studio_state` (and `list_presets` if no tree exists yet),
    2. Use `select_preset`, `search_parameters`, `set_tree_basics` (age 12–60), and `apply_patch` (never `/traits/wood/*`) to sculpt the requested tree,
    3. Call `capture_view` after edits to visually verify the result and iterate if needed,
    4. Return strict JSON matching `{ type: "gift_design_update", requestId, species, age, rows, newSpecimen, reply, clue }` with a warm concise reply in the recipient's language (German or English) and a short poetic valley clue.
  - Validate and sanitize Codex's final JSON before emitting `{ reply: JSON.stringify(...) }` on stdout; never leak raw stderr/prompt contents on error.

## Acceptance Criteria
1. `apps/gift/gift-mcp.ts` + `apps/gift/gift.tsx` + `apps/gift/gift-stage.ts`: `/gift/<token>` opens a hosted Telperion MCP session on live `chnl` design, executes MCP tools including `capture_view` against the live WebGPU canvas, blocks `/traits/wood/*` and publish/research tools, shows live progress while Astra works, and persists the exact final MCP-sculpted tree via `POST /api/gifts/<token>/draft`.
2. `library/gift-rows.ts` + `library/gifts.ts`: every non-`/traits/wood/` catalogue parameter is admissible within catalogue bounds, `/traits/wood/*` remains rejected, `seed` persists cleanly, and `LIMITS.json` is `16 KiB`.
3. `scripts/gift-turn-handler.mjs`: invokes `codex exec -m gpt-6.3-astra` wired to the allowlisted Telperion MCP URL + `sessionCode` in an isolated empty temp directory with sanitized env and strict JSON output schema; rejects untrusted MCP URLs, bad session codes, and TOML/arg injection fail-closed before spawning.
4. Automated tests cover:
   - `tests/gifts.test.ts`: expanded non-wood row admission, `/traits/wood/*` refusal, `seed` persistence, `16 KiB` cap.
   - `apps/gift/gift-mcp.test.ts` & `apps/gift/chnl-client.test.ts`: gift MCP `Host` tool allow/refusal (`capture_view`, `apply_patch`, `/traits/wood/*`, `publish_to_library`, age clamping), `mcp` payload inclusion, 240s turn timeout, and final draft reconciliation.
   - `scripts/gift-agent.test.mjs`: stubbed `GIFT_CODEX_BIN` end-to-end tests verifying argv, empty cwd, stripped secret env vars, allowlisted MCP URL enforcement, fail-closed rejection of malicious MCP URLs/session codes, multi-turn history forwarding, and offline mode (`GIFT_DESIGNER_MODE=offline`).
5. Live browser harness proof on `/gift/<token>` verifies WebGPU rendering, live MCP session connection + `capture_view` / `apply_patch` execution against the live gift canvas, and clean draft/carving persistence (per `AGENTS.md`).
6. Cross-family code review (`gemini-4-neon` on Piniburger) and security review pass with 0 open findings, and PR is opened (do not merge without explicit merge consent).

## Decision Context

Main Codex uses gpt-6.3-astra per operator selection. The host confirmed the
existing relay WebSocket path is the only URL exception. Use Studio's
`set_view` and `capture_view` camera arguments. The desk runner strips the
environment, so operator flags select its dedicated Codex home, executable,
model, offline mode and loopback access. Disable transcript forwarding.
The server rebuilds a live turn from the preset so resets persist even when
the species is unchanged. The renderer and public relay protocol stay unchanged.

See the [verification summary](../../evidence/wire-codex-astra-6-3-through-live-telperion-mcp-for-visual/RESULT.md).

## Friction

The session browser had no WebGPU adapter. The headless Vulkan fallback and
scripted peer took about two minutes to set up. An adapter-enabled session
browser would save the switch. The first queued gate received SIGTERM after
3m22s at 2.6 GB peak memory. A persistent user service kept the same queue
and limits through the next run. Both are local harness observations.
