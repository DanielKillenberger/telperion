# Result: studio-remote-mcp-bridge

A visitor can start a live session in Studio's AI Fit tab and drive that tab's
tree from any MCP client through the `telperion-mcp` Worker. The relay, the
Durable Object and Studio's client pass Vitest end to end and a `wrangler dev`
rehearsal in workerd. The real Studio page answered relay calls through workerd
at 1280×900 and 390×844. The half that needs a finished WebGPU build (a patch
regrowing on screen, a captured viewport image) is proven only in Vitest: this
desk has no hardware WebGPU adapter for an agent's browser (`FRICTION.md`).
The Worker is not deployed.

Scope change after round 3 (13 Dec 2026): `killenberger.com` is on Vercel DNS,
not a Cloudflare zone, so the Worker serves its own `workers.dev` host
(`workers_dev = true`, no routes; `wrangler deploy --dry-run` lists both
bindings) and Studio reads the relay from `VITE_TELPERION_MCP_URL`, which
`deploy-site.yml` passes from the repository variable. The live checks below
ran before this change, against `wrangler dev` on localhost, which the change
does not affect. The Pages Service Binding path is documented, not built or run.

Scope change after round 5 (13 Dec 2026, owner update relayed by the parent
run): the six `telperion_*` tools became the sixteen workflow tools of R7,
covering inspect, fit, research, view, scene, metadata and publish. Research
and names are one draft, validated by the library's own `provenance()` and
`details()`, shown in the new Specimen card and prefilled into the Publish
dialog, which now shares `apps/studio/publish.ts` with `publish_to_library`.

## Requirements

| Req | State | Evidence |
|---|---|---|
| R1 MCP endpoint | met | `workers/mcp/mcp.test.ts` (initialize with version negotiation, notification 202, ping, sixteen tools, local `list_presets`, envelope and parse errors, 405 on GET/DELETE); workerd rehearsal |
| R2 Session relay | met | create → connect with token subprotocol → takeover (4001) → wrong token 403 → unknown code 404 → alarm deletes state; 25 s timeout under fake timers; workerd echoed `telperion.v1` and auto-answered `ping` |
| R3 Bounds | met | per-IP 429 (Vitest and workerd), 64 KiB body 413, 64 KiB reply refused, 256 KiB screenshot dropped with a note, invalid image dropped, non-finite numbers refused, `session_offline` text; storage is the object's own record, deleted by its alarm |
| R4 Studio client | met in Vitest; live in part | patch through `applyPatch` and `tools.apply` (shared timeline, citations), uncited wood and unknown paths refused, set view, revert, hidden-tab refusal, queued calls dropped on close, bounded WebP/JPEG encoder. Live page: refusals, get_tree state, `pending` guard; build-dependent replies inconclusive |
| R5 AI Fit tab | met | screenshots below; developer section closed by default at both sizes; prompt copy holds code, URL and notes; no horizontal overflow; no console errors |
| R6 Proof | met except live WebGPU | tests, deploy doc, gallery, checks below, review |
| R7 Workflow toolset | met in Vitest; live in part | `apps/studio/fit/mcp-tools.test.ts` (draft append/replace/remove and the library's refusals, every camera shot and refusal, state, presets, dials paging, select, basics, patch with shared and per-row citations, view, scene and the `exposure` refusal, hidden tab, publish preview, `ready_to_publish`, `not-ready`, `published`, `offline`, Turnstile `awaiting_user_confirmation`); `workers/mcp/mcp.test.ts` fits and publishes end to end through the Worker. Live page: below. Scene, camera and capture need a drawn tree, so they are inconclusive live |

## Live checks

- `raw/wrangler-rehearsal.txt`: `npx wrangler dev -c workers/mcp/wrangler.mcp.toml`
  then a Node client: initialize `2025-06-18`, notification 202, GET 405, six
  tools, create, offline call, wrong token refused, tab connected with protocol
  `telperion.v1`, keepalive pong, get/patch with image, `screenshot_too_large`,
  body 413, offline after close, 4 of 12 extra creations limited.
- `qa-live.mjs` with `HOLD_RENDERER=1` (`raw/qa-live.txt`): the real Studio tab,
  its renderer and adapter request held pending, against workerd. Per viewport:
  developer section closed, session code shown, prompt carries code, notes and
  URL, `get_tree` returns European beech 40 y seed 1 step 0 with notes,
  unknown path, uncited wood and bad view refused with their hints, a valid
  patch reports `still-growing` after 23 s and a second patch `pending`,
  Disconnect makes the next call `session_offline`, no page errors.
- The same script after R7 (`raw/qa-live.txt`, both viewports): sixteen
  tools listed; `get_studio_state` names the tree, view, notes and the
  missing `common_name`, `author`, `licence`; `list_presets` "oak" finds
  `oregon-white-oak` and reports the community library `offline` (vite dev
  serves no `/api/trees`, the page's one 404); `get_dials` "leaves" 46 rows;
  a bad reference URL refused by the library's rule; after
  `set_tree_metadata` only `licence` is missing; `get_publish_payload` holds
  the name, the source and the `/traits/wood/rhoDry` citation; `set_scene`
  answers `no-renderer` while held; `publish_to_library` returns
  `ready_to_publish` and opens the Publish dialog with every field filled.
- Without the hold, the script ends `INCONCLUSIVE no WebGPU adapter` here.

Gallery (`/tmp/telperion-gallery/remote-mcp/`, copies of `raw/*.png`):
`desktop-1-idle`, `desktop-2-developer-collapsed`, `desktop-3-live-session`,
`desktop-4-specimen`, `desktop-5-connect-guide`, `desktop-6-publish-filled`,
`phone-1-idle`, `phone-2-developer-collapsed`, `phone-3-live-session`,
`phone-4-specimen`, `phone-6-publish-filled`. Each was viewed; the first pass
found the connect guide inheriting the timeline's dots, the copy button
shrinking to "Copied" and an unlabelled notes box, and the R7 pass found the
Publish dialog's new notes textarea unstyled; all fixed before the next pass.
A long reference URL in the Specimen card wraps mid-word, which keeps it
inside the card at 390 px.

## Checks

| Check | Result |
|---|---|
| `npm run typecheck` | pass |
| `npm test` | 44 files, 383 tests pass after R7 and review round 6 (43 files, 373 tests at 1952bb5a7 and 868421b9d) |
| `gate.py` on 12f9b7e01 (final code) | exit 1: node suite 44 files, 383 passed; package check passed; Rust core, wasm and tune skipped on green receipts; `rust-render`'s failed set reran 3 passed, 2 refused with "Parent device is lost". No file under `crates/` changed |
| `wrangler deploy --dry-run` after R7 | pass, 117 KiB, both bindings listed |
| `npm run site:build` | pass |
| `generation_limit_guard`, `compile_size` | pass |
| `node scripts/artifact-budgets.mjs` | pass (ceilings only, no PR base) |
| `telperion-heavy 8 --threads 4 -- python3 scripts/gate.py --full` (868421b9d) | exit 1: 1,030 run, 1,025 passed, 5 failed, 54 skipped; core without geometry 157 passed. All 5 failures are `rust-render` tests refused a GPU device with "Parent device is lost"; this branch changes no file under `crates/` |
| `gate.py` on f825dec72 | exit 1: node suite 373 passed, package check passed, the same 5 `rust-render` tests refused with "Parent device is lost". d4b5a3e7e after it changes only docs and comments |
| relay tests under load | `live()` waited one macrotask for the tab's socket and failed about 1 run in 4 under load; now waits for the connected status; 18 runs, three at a time, all passed |
| `gate.py` on 1952bb5a7 | exit 1: node suite 373 passed, package check passed, Rust suites skipped on green receipts except `rust-render`, whose failed set reran 4 of 5 still refused with "Parent device is lost" |

## Review

Cross-family review on Main Codex, `gpt-6.3-astra`, one reviewer across the
correctness, contracts and integration lenses.

- Round 1 (868421b9d): NEEDS_WORK, 19 findings (C-S1..7, K-S1..7, I-S1..5).
  All fixed except cancelling a patch at the 25 s timeout (C-S2, I-S1),
  declined: old trees grow longer than 25 s (oak at 200 years, 104 s) and the
  owner rules out artificial limits; the reply says `still-growing` and the
  `pending` guard stops a second edit. The reviewer accepted the decline.
- Round 2 (6a4b72bc1): NEEDS_WORK, 2 findings (image metadata outside the
  64 KiB cap, scalar `params`). Both fixed.
- Round 3 (1952bb5a7): SHIP, 0 open findings.
- Round 4 (f825dec72, the workers.dev scope change): NEEDS_WORK, 3 findings
  (documented forwarder typed with an undeclared `Fetcher`, a stale spec
  boundary, a stale Worker header). All fixed.
- Round 5 (d4b5a3e7e): SHIP, 0 open findings.
- Round 6 (af7378c07, the sixteen-tool scope change): NEEDS_WORK, 6 findings.
  S12 edits had lost their screenshot; S13 a long shared source passed the
  patch but failed the library's citation limit at publish; S14 a tree
  published by the tool left the open dialog able to post it again; S15 a
  tool call re-keyed a dialog that was posting; S16 a refused camera had
  already moved the view; S17 the reported distance range could hold values
  the tool refused. All fixed: one posting lock in `publish.ts` replaces the
  tool-only one.
- Round 7 (f34da4483): NEEDS_WORK, 1 finding. S16 again: the leaf view frames
  one leaf with its own distance range, so the distance is now judged in the
  view the request lands in, and a refusal restores the view and orbit.
- Round 8 (6aaadb98c): SHIP, 0 open findings.

## Friction

Two entries (`FRICTION.md`). No WebGPU adapter for an agent's browser on this
desk: a local setup problem on the owner's machine, so reported, not specced.
The held QA run stalling on its first click under the Vulkan flags: fixed in
`qa-live.mjs`, which launches a held run without the GPU flags.
