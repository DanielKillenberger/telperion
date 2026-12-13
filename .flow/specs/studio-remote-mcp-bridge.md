---
id: studio-remote-mcp-bridge
title: Drive the live Studio tree from Claude, ChatGPT or a coding agent over a hosted MCP relay
after: [studio-fit-loop]
---

## Goal

On telperion.killenberger.com the AI Fit tab opens on a terminal command
(`node scripts/studio-bridge.mjs SESSION …`) that only works from a clone of
this repository. The owner approved (13 Dec 2026) a hosted remote MCP server
(first planned at `https://telperion.killenberger.com/mcp`; served from the
Worker's `workers.dev` host, see "Worker beside Pages"), relayed by a Cloudflare Worker
and Durable Object into the visitor's open Studio tab, so anyone with Claude.ai
(Pro/Max), ChatGPT (Plus/Pro), Cursor, Claude Code or Codex can inspect and
edit their live WebGPU tree from the subscription they already pay for: no
install, no API key, no server GPU.

## Acceptance Criteria

- **R1 MCP endpoint.** `POST /mcp` speaks MCP Streamable HTTP JSON-RPC 2.0
  (`initialize`, `notifications/initialized`, `tools/list`, `tools/call`,
  `ping`) with JSON responses; `GET` and `DELETE /mcp` answer 405. The
  sixteen tools of R7: `list_presets` without a `session_code` answers from
  the generated catalogue inside the Worker; every other call takes a
  `session_code` and runs in the Studio tab, returning state and, for edits
  and captures, a viewport image content block. Tool failures return
  `isError` results with an actionable message; malformed JSON-RPC returns
  JSON-RPC errors.
- **R2 Session relay.** `POST /api/mcp/sessions` creates a session with an
  `XXXX-XXXX` Crockford base32 code (40 bits) and a secret host token,
  returning `{ sessionCode, hostToken, wsUrl, mcpUrl, expiresAt }`.
  `GET /api/mcp/sessions/:code/ws` upgrades only with the host token (sent as
  a WebSocket subprotocol, never in the URL) and refuses others; a newer host
  connection replaces the older. Tool calls are correlated to the tab with a
  25 s timeout. A Durable Object alarm deletes the session and closes its
  socket after 30 minutes without activity.
- **R3 Bounds.** Session creation is rate limited per IP; a request body or a
  tab reply above 64 KiB of JSON is refused; a screenshot above 256 KiB is
  dropped with a note; a call with no tab connected returns `session_offline`
  telling the AI to ask the user to keep Studio open. Nothing outlives the
  session: no database, no KV, no R2.
- **R4 Studio client.** `apps/studio/fit/mcp-client.ts` answers relay calls
  through the existing Fit session: `applyPatch` validation and the
  `/traits/wood/` citation guard, one timeline shared with manual and
  OpenRouter edits, revert, and Publish to Library. `mcp-client.ts` is the
  transport; `mcp-tools.ts` runs the tools against a small `Host` the AI Fit
  tab builds from Studio's own state. A patch or view change
  waits for the matching build, then captures a bounded WebP (JPEG fallback)
  of the canvas; with no capturable canvas the reply says so and carries no
  image.
- **R5 AI Fit tab.** At 1280×900 and 390×844 the tab leads with two choices:
  **Connect Claude / ChatGPT / agent** ("Use your Claude Pro, ChatGPT Plus,
  or coding agent — no API key needed.", one-click **Start live session**)
  and **Chat in this page** (**Sign in with OpenRouter ↗**, API keys under
  Advanced). A live session shows the code, the MCP URL (`VITE_TELPERION_MCP_URL`, else
  `${origin}/mcp`, else `http://localhost:8787/mcp` on localhost), copy
  buttons, **Copy prompt for Claude / ChatGPT** (code, URL and the user's
  research notes), a status pill (`Waiting for AI…`, `AI inspecting tree…`,
  `Applied Step N`, `Disconnected — Reconnect`) and **Disconnect**. The local
  `studio-bridge.mjs` bridge sits in a collapsed **Developer: Local CLI
  bridge** section and keeps working.
- **R6 Proof.** Vitest covers the MCP methods, both local tools and the full
  round trip (create → tab connects → get → patch valid, unknown path and
  uncited wood refused → set view → revert → offline, wrong host token, body
  and screenshot caps). `docs/remote-mcp-deploy.md` gives deploy, the two ways Studio reaches
  the relay and local rehearsal. Desktop and phone screenshots of the idle tab, a live
  session and the collapsed developer section, live browser proof, the named
  checks and the full gate, and a cross-family review to SHIP.
- **R7 Workflow toolset (owner update, 13 Dec 2026, relayed by the parent
  run).** Every species fitting and publishing action in Studio is one MCP
  tool. Inspect: `get_studio_state`, `list_presets(query?,
  include_community?)`, `get_dials(filter?, offset?)` (paged under the 64 KiB
  reply cap), `get_timeline`. Fit: `select_preset(id)`,
  `set_tree_basics(age?, seed?)`, `apply_patch(set, note?, source?,
  citations?)`, `revert_to_step(step)`, `add_research(notes?, sources?,
  citations?, replace?)`, `remove_research(url?, citation_path?,
  clear_notes?)`. View: `set_view(view?, camera?)` with a named shot (`frame`,
  `front`, `side`, `back`, `top`, `closeup_bark`, `closeup_crown`) or `{yaw,
  pitch, distance, target}`, `set_scene` (wind, sun elevation, azimuth and
  colour, sky zenith and horizon, ground colour), `capture_view(view?,
  camera?)` returning an image. Publish: `set_tree_metadata`,
  `get_publish_payload`, `publish_to_library`. Research and metadata are one
  draft, validated by the library's own `provenance()` and `details()` (no
  second table), shown in the AI Fit tab's **Specimen for the library** card
  with remove buttons and an editable notes box, and prefilled into the
  Publish dialog. `publish_to_library` never bypasses Turnstile: with a site
  key it opens the filled dialog and returns `awaiting_user_confirmation`;
  without one, no `confirm` opens it and returns `ready_to_publish`, and
  `confirm: true` publishes through the same `publish.ts` as the dialog,
  returning `published` or `offline`. Draw tools refuse a hidden tab by
  name. Vitest covers each tool, its refusals and the three publish paths.

## Boundaries

No deploy of the Worker (the owner deploys with the doc). The Pages deploy
workflow changes only to pass `VITE_TELPERION_MCP_URL` to the site build. No accounts, OAuth or persistence on the relay. No
change to the generator, renderer, `tune` or the local bridge's protocol. No
package version bump, no CHANGELOG edit, no merge.

## Decision Context

- **Worker beside Pages.** Pages Functions cannot export a Durable Object
  class, so the relay is its own Worker (`workers/mcp/`, config
  `wrangler.mcp.toml`). It was first planned on `telperion.killenberger.com`
  zone routes; the host's DNS check (13 Dec 2026, relayed by the parent run)
  found `killenberger.com` on Vercel DNS, not a Cloudflare zone, with
  `telperion.killenberger.com` a CNAME to Pages. So the Worker serves its own
  `workers.dev` host (`workers_dev = true`, no routes) and deploys with only
  Account → Workers Scripts: Edit. Studio reads the relay from
  `VITE_TELPERION_MCP_URL` at build time (`deploy-site.yml` passes the
  repository variable), else same-origin `/mcp`, which a Pages Service
  Binding with two forwarding functions could serve; the deploy doc gives both
  and marks the binding path as not run here.
- **Stateless MCP.** The endpoint issues no `Mcp-Session-Id`: every call names
  its Studio session code, so any client, restarted or not, can drive it.
- **Hibernating WebSocket.** The Durable Object accepts the tab with the
  hibernation API and answers the tab's `ping` with an automatic `pong`, so an
  idle session bills no duration; pending calls live in memory only while a
  call is in flight, which keeps the object awake. The session's token hash
  and expiry sit in the object's own storage until the alarm deletes them.
- **Host token as subprotocol.** Browsers cannot set WebSocket headers, and a
  token in the URL lands in access logs; the second subprotocol carries it and
  the server echoes only `telperion.v1`. The object stores only its SHA-256.
- **Who may drive.** The session code is the capability for tool calls, as a
  meeting code is; 40 bits against a per-IP creation limit and a 30-minute
  life. The host token alone decides which tab answers.
- **Rate limit binding.** Creation uses the Workers rate-limiting binding
  keyed by `CF-Connecting-IP`; a deploy without the binding refuses session
  creation by name rather than running unlimited.
- **One history.** MCP edits go through the Fit session's `tools`
  (`applyPatch`, `apply`, `revert`), the same object the OpenRouter loop
  drives, so the timeline, citations and Export are shared. `applyPatch` now
  also takes per-path citations (`{ path: source }`) beside the single source
  string the chat loop sends.
- **No exposure.** The owner's update listed `exposure` among the scene
  fields, but the renderer has no exposure row (its scene rows are sun,
  sky, ground, haze and wind). `set_scene` refuses `exposure` as an unknown
  field rather than ignoring it; adding exposure is a renderer change, out of
  this spec's boundary.
- **One publish path.** The dialog and `publish_to_library` both call
  `apps/studio/publish.ts`, which validates with the library's
  `submission()`, builds the tree's bytes and posts with the Turnstile token.
  The MCP path sends an empty token, so a site with a Turnstile secret
  refuses it server-side as well; the tab never tries.
  `publish.ts` posts one tree at a time: a second publication from either
  path is refused, and `publish_to_library` is refused before it reopens a
  dialog that is posting. A tree an AI client publishes while the dialog is
  open turns the dialog into its link, so the open form cannot post it twice.
- **Camera through the stage.** The render stage gains `orbit()` and
  `look(orbit)`, the orbit it already keeps; named shots are arithmetic on
  the framed orbit and the tree's bounds, with no renderer change. A
  camera's shape is checked before the view moves and its distance against
  the range of the view it lands in (the leaf view frames one leaf); a
  refusal puts the previous view and orbit back.
- **Tests in Node.** The relay's logic sits behind small socket and storage
  interfaces, so Vitest drives the Worker, the Durable Object and the Studio
  client together in Node with an in-memory namespace; a `wrangler dev`
  rehearsal proves the same code in workerd.

## Digest

- [inferred] 405 on `GET`/`DELETE /mcp` rather than an SSE stream: no tool
  needs server-initiated messages.
- [inferred] Activity that keeps a session alive is creation, a host connect
  and a tool call; keepalive pings do not.
- [inferred] `hostToken` is returned beside the requested fields.
- [inferred] The research-notes box sits in the Specimen card; its text is
  the draft's notes, which the copied prompt, `get_studio_state` and the
  published tree carry.
- [inferred] Changing age or seed through `set_tree_basics` reframes the
  camera, as Studio's own age and seed controls do.

Thesis: one hosted relay turns any MCP client into the Fit loop's driver,
through the same validation and timeline the page already has.

| In | Out |
|---|---|
| R1–R3 Worker, Durable Object, bounds | deploying it, accounts, storage |
| R4 Studio client on the Fit session | generator, renderer, `tune` |
| R5 tab layout, R6 tests, docs, QA | version, changelog, merge |
| R7 workflow tools, draft, Specimen card | exposure row, Turnstile bypass |

No open questions.
