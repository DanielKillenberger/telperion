# Result: studio-remote-mcp-bridge

A visitor can start a live session in Studio's AI Fit tab and drive that tab's
tree from any MCP client through the `telperion-mcp` Worker. The relay, the
Durable Object and Studio's client pass Vitest end to end and a `wrangler dev`
rehearsal in workerd. The real Studio page answered relay calls through workerd
at 1280×900 and 390×844. The half that needs a finished WebGPU build (a patch
regrowing on screen, a captured viewport image) is proven only in Vitest: this
desk has no hardware WebGPU adapter for an agent's browser (`FRICTION.md`).
The Worker is not deployed.

## Requirements

| Req | State | Evidence |
|---|---|---|
| R1 MCP endpoint | met | `workers/mcp/mcp.test.ts` (initialize with version negotiation, notification 202, ping, six tools, both catalogue tools, envelope and parse errors, 405 on GET/DELETE); workerd rehearsal |
| R2 Session relay | met | create → connect with token subprotocol → takeover (4001) → wrong token 403 → unknown code 404 → alarm deletes state; 25 s timeout under fake timers; workerd echoed `telperion.v1` and auto-answered `ping` |
| R3 Bounds | met | per-IP 429 (Vitest and workerd), 64 KiB body 413, 64 KiB reply refused, 256 KiB screenshot dropped with a note, invalid image dropped, non-finite numbers refused, `session_offline` text; storage is the object's own record, deleted by its alarm |
| R4 Studio client | met in Vitest; live in part | patch through `applyPatch` and `tools.apply` (shared timeline, citations), uncited wood and unknown paths refused, set view, revert, hidden-tab refusal, queued calls dropped on close, bounded WebP/JPEG encoder. Live page: refusals, get_tree state, `pending` guard; build-dependent replies inconclusive |
| R5 AI Fit tab | met | screenshots below; developer section closed by default at both sizes; prompt copy holds code, URL and notes; no horizontal overflow; no console errors |
| R6 Proof | met except live WebGPU | tests, deploy doc, gallery, checks below, review |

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
- Without the hold, the script ends `INCONCLUSIVE no WebGPU adapter` here.

Gallery (`/tmp/telperion-gallery/remote-mcp/`, copies of `raw/*.png`):
`desktop-1-idle`, `desktop-2-developer-collapsed`, `desktop-3-live-session`,
`desktop-4-after-inspect`, `desktop-5-connect-guide`, `phone-1-idle`,
`phone-2-developer-collapsed`, `phone-3-live-session`, `phone-4-after-inspect`.
Each was viewed; the first pass found the connect guide inheriting the
timeline's dots, the copy button shrinking to "Copied" and an unlabelled notes
box, all fixed before the second pass.

## Checks

| Check | Result |
|---|---|
| `npm run typecheck` | pass |
| `npm test` | 43 files, 369 tests pass at 868421b9d; 99 Studio and relay tests pass after round 1 |
| `npm run site:build` | pass |
| `generation_limit_guard`, `compile_size` | pass |
| `node scripts/artifact-budgets.mjs` | pass (ceilings only, no PR base) |
| `telperion-heavy 8 --threads 4 -- python3 scripts/gate.py --full` | GATE |

## Review

REVIEW
