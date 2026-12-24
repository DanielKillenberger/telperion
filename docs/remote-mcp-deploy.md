# Remote MCP relay

The MCP URL shown in Studio's AI Fit tab lets a visitor drive their own live
Studio tree from Claude.ai, ChatGPT, Cursor, Claude Code or Codex. The relay is
the `telperion-mcp` Worker in `workers/mcp/`; the spec is
`studio-remote-mcp-bridge`. Nothing renders on the server: the visitor's tab
grows and draws the tree, and the relay only passes tool calls between the AI
client and that tab.

```
AI client ──POST /mcp──▶ Worker ──stub.fetch──▶ StudioSession (one per code)
                                                    │ hibernating WebSocket
Studio tab ──POST /api/mcp/sessions, then GET …/ws──┘
```

- `POST /mcp`: MCP Streamable HTTP, JSON responses, no `Mcp-Session-Id`.
  Eighteen tools (below) and one MCP prompt (`report-engine-gap`, served via
  `prompts/list` and `prompts/get`). `list_presets` without a `session_code`
  and `draft_engine_gap_issue` answer in the Worker (the latter optionally
  reads live `get_studio_state` when `session_code` is passed); every other
  tool call goes to the tab named by `session_code`.
- `POST /api/mcp/sessions`: a code like `K7M4-Q2P9` (40 bits, Crockford base32)
  and a host token. Ten per address per minute (`CREATE_LIMIT`).
- `GET /api/mcp/sessions/:code/ws`: the tab's socket. The host token rides as
  the second WebSocket subprotocol after `telperion.v1`; the object keeps only
  its SHA-256.
- Limits: 64 KiB request body and tab reply, 256 KiB screenshot (dropped with a
  note), 25 s per call, session deleted by the object's alarm after 30 minutes
  without a call or connect. No KV, D1 or R2.

## Tools

The schemas are `workers/mcp/src/tools.ts`. The Worker handles
`draft_engine_gap_issue` and sessionless `list_presets` directly; the tab runs
the live Studio tools in `apps/studio/fit/mcp-tools.ts`, through the same Fit
session, row table and library validation as the page's own controls.

| Group | Tools |
|---|---|
| Inspect | `get_studio_state`, `list_presets(query?, include_community?)`, `search_parameters(query?, group?, changed_only?, active_only?, limit?)`, `get_parameters(filter?, offset?)`, `get_timeline` |
| Fit | `select_preset(id)`, `set_tree_basics(age?, seed?)`, `apply_patch(set, note?, source?, citations?)`, `revert_to_step(step)`, `add_research(notes?, sources?, citations?, replace?)`, `remove_research(url?, citation_path?, clear_notes?)` |
| View | `set_view(view?, camera?)`, `set_scene(wind?, sun_elevation?, sun_azimuth?, sun_color?, sky_zenith?, sky_horizon?, ground_color?)`, `capture_view(view?, camera?)` |
| Publish | `set_tree_metadata`, `get_publish_payload`, `publish_to_library(confirm?)` |
| Report | `draft_engine_gap_issue(target_species, missing_capability, dials_checked, boundary_attempts, why_unreachable, proposed_continuous_fix, references?, session_code?)` |

- `report-engine-gap` is an MCP **prompt** (`prompts/list` / `prompts/get`),
  not a tool; `draft_engine_gap_issue` is the callable **tool**
  (`tools/call`). Together they encode Telperion's 5-step
  Proof-of-Unreachability Protocol. In a clone of the repository
  `scripts/tree-check/sorting.md` takes its place and writes a spec. The tool has zero side
  effects: it validates that parameters were audited and concrete boundary
  experiments were run, optionally enriches the draft with live Studio state
  when `session_code` is provided and online, and returns standardized
  Markdown, a 1-click pre-filled GitHub new-issue URL (safely truncated if
  longer than ~7,500 chars), and a shell-safe `gh issue create` heredoc
  command with `approval_required: true`. The command passes no `--label`,
  so it files even where the repository has no `engine-gap` label (`labels`
  in the reply is a recommendation; the `[engine-gap]` title prefix keeps
  issues findable). It never posts an issue itself.

- A camera is a shot (`frame`, `front`, `side`, `back`, `top`,
  `closeup_bark`, `closeup_crown`) or `{yaw, pitch, distance, target}` in
  degrees and metres, inside the orbit's own distance range.
- `set_scene` takes no `exposure`: the renderer has no exposure row, so the
  field is refused as unknown rather than ignored.
- `publish_to_library` never bypasses Turnstile. Without `confirm`, an
  incomplete draft returns `incomplete_draft` with `missing_fields` without
  opening the form. Once all required fields and citations are set,
  where the site has a Turnstile key it opens Studio's filled form and returns
  `awaiting_user_confirmation`, with a reply that tells the visitor to do the
  check in the Studio tab and press Add to library; without a key, a dry-run
  opens the filled form
  and returns `ready_to_publish`, and `confirm: true` publishes (`published`
  with the tree's URL, or `offline` when the library is not reachable).
- `/traits/wood/` rows still need a source per row; the citations travel to
  the published tree with the research notes and reference URLs.

## Deploy

`killenberger.com` is served by Vercel DNS, not a Cloudflare zone
(`telperion.killenberger.com` is a CNAME to Cloudflare Pages), so the Worker
cannot claim paths on the site's host with zone routes. It serves its own
`workers.dev` host (`workers_dev = true`, no `routes`).

`.github/workflows/deploy-site.yml` deploys the Worker after the Pages site on
every green `Tests` run of a `master` push and on every dispatch, from the same
commit, with the same `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID`
secrets. That token therefore also needs Account → Workers Scripts: Edit (no
zone permission). The Worker bundles from committed sources alone, so the step
needs no install or build. To deploy by hand:

```sh
npx wrangler login            # or CLOUDFLARE_API_TOKEN with Workers Scripts: Edit
npx wrangler deploy -c workers/mcp/wrangler.mcp.toml
```

`wrangler.mcp.toml` declares the `StudioSession` Durable Object (SQLite class,
migration `v1`) and the `CREATE_LIMIT` rate-limit binding. The deploy prints
the Worker's URL, `https://telperion-mcp.<account subdomain>.workers.dev`.
Check it:

```sh
MCP=https://telperion-mcp.<account subdomain>.workers.dev/mcp
curl -si "$MCP" | head -1                                          # HTTP/2 405
curl -s -X POST "$MCP" -H 'Content-Type: application/json' \
  -d '{"jsonrpc":"2.0","id":1,"method":"ping"}'                     # {"jsonrpc":"2.0","id":1,"result":{}}
```

### Telling Studio where the relay is

Studio reads `VITE_TELPERION_MCP_URL` at build time: the relay's base URL or
its `/mcp` URL (`/mcp` is added when missing). Unset, Studio uses
`${location.origin}/mcp` on a public host and `http://localhost:8787/mcp` on
localhost. Choose one of:

1. **Direct workers.dev (simplest).** Set the repository variable to the
   Worker's URL, `gh variable set VITE_TELPERION_MCP_URL --body
   https://telperion-mcp.<account subdomain>.workers.dev`; `deploy-site.yml`
   passes it to `npm run site:build`. The AI client and the tab both talk to
   the workers.dev host. The Worker answers every origin with CORS `*` and
   keeps no cookies, so nothing else is needed. Visitors see the workers.dev
   URL in the card.
2. **Pages Service Binding (same-origin URL).** Leave the variable unset, so
   Studio shows `https://telperion.killenberger.com/mcp`, and let Pages
   Functions forward the two paths to the Worker. This is not in the
   repository. It needs:
   - a service binding in the root `wrangler.toml` (Pages project `telperion`):

     ```toml
     [[services]]
     binding = "MCP"
     service = "telperion-mcp"
     ```

   - two typed functions that pass the request through unchanged,
     `functions/mcp.ts` and `functions/api/mcp/[[path]].ts`, each
     `export const onRequest = ({ request, env }: { request: Request; env: { MCP: { fetch(request: Request): Promise<Response> } } }) => env.MCP.fetch(request);`
     (a structural type, as `workers/mcp/src/types.ts` does, since the
     repository does not load the Workers type globals).
     The more specific `functions/api/mcp/` route takes `/api/mcp/*` ahead of
     the library's `functions/api/[[path]].ts` catch-all, which would
     otherwise answer 404.
   - the functions deploy: `deploy-site.yml` deploys `functions/` only once
     `wrangler.toml`'s `database_id` is a real D1 id
     (`docs/public-library-deploy.md`). While it is the placeholder, the site
     deploys statically, same-origin `/mcp` is a 404, and Studio's Start live
     session reports the failure.

   Neither the forwarding nor the tab's WebSocket upgrade through a Pages
   Function has been run here. Check both after setting it up, with the curl
   lines above against `https://telperion.killenberger.com/mcp` and one live
   session.

## Local rehearsal

```sh
npx wrangler dev -c workers/mcp/wrangler.mcp.toml --port 8787   # relay on localhost:8787
npm run dev                                                      # Studio; AI Fit uses localhost:8787
claude mcp add --transport http telperion-local http://localhost:8787/mcp
```

Start a live session in Studio's AI Fit tab and give the code to the agent.
Studio derives the tab's socket URL from the relay it called, not from the
Worker's own `wsUrl`, so a proxy or a rewritten host cannot point the tab
elsewhere. The Vitest suite (`workers/mcp/mcp.test.ts`) runs the Worker, the
object and Studio's client together in Node without workerd.

## Connecting an AI client

`<MCP URL>` is the URL the AI Fit card shows.

| Client | Add the server |
|---|---|
| Claude.ai | Settings → Connectors → Add custom connector, `<MCP URL>` |
| ChatGPT | Settings → Apps & Connectors → Advanced → Developer mode → Create, no authentication |
| Claude Code | `claude mcp add --transport http telperion <MCP URL>` |
| Codex | `[mcp_servers.telperion]` with `url = "<MCP URL>"` in `~/.codex/config.toml` |
| Cursor | Settings → MCP → Add, `{"url": "<MCP URL>"}` |

The menu paths above are the clients' own and may move; they were not
exercised against a deployed relay.
