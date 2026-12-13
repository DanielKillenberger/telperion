# Remote MCP relay

`https://telperion.killenberger.com/mcp` lets a visitor drive their own live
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
  `telperion_search_traits` and `telperion_list_presets` answer in the
  Worker; `telperion_get_tree`, `telperion_patch_tree`, `telperion_set_view`
  and `telperion_revert_tree` go to the tab named by `session_code`.
- `POST /api/mcp/sessions`: a code like `K7M4-Q2P9` (40 bits, Crockford base32)
  and a host token. Ten per address per minute (`CREATE_LIMIT`).
- `GET /api/mcp/sessions/:code/ws`: the tab's socket. The host token rides as
  the second WebSocket subprotocol after `telperion.v1`; the object keeps only
  its SHA-256.
- Limits: 64 KiB request body and tab reply, 256 KiB screenshot (dropped with a
  note), 25 s per call, session deleted by the object's alarm after 30 minutes
  without a call or connect. No KV, D1 or R2.

## Deploy

The Pages deploy (`.github/workflows/deploy-site.yml`) does not deploy the
Worker. Deploy it by hand with an account that owns the `killenberger.com`
zone:

```sh
npx wrangler login            # or CLOUDFLARE_API_TOKEN with Workers and Routes edit
npx wrangler deploy -c workers/mcp/wrangler.mcp.toml
```

`wrangler.mcp.toml` declares the `StudioSession` Durable Object (SQLite
class, migration `v1`), the `CREATE_LIMIT` rate-limit binding and two zone
routes:

| Route | Serves |
|---|---|
| `telperion.killenberger.com/mcp*` | the MCP endpoint |
| `telperion.killenberger.com/api/mcp/*` | session creation and the tab's socket |

Everything else on the host stays with the Pages project. The site build reads
`VITE_MCP_URL` when the relay lives elsewhere; unset, Studio uses
`${location.origin}/mcp` on a public host and `http://localhost:8787/mcp` on
localhost.

That a zone route takes these paths ahead of the Pages custom domain is
inferred, not checked. Prove it after the first deploy; both must answer from
the Worker, not the site:

```sh
curl -si https://telperion.killenberger.com/mcp | head -1          # HTTP/2 405
curl -s -X POST https://telperion.killenberger.com/mcp \
  -H 'Content-Type: application/json' \
  -d '{"jsonrpc":"2.0","id":1,"method":"ping"}'                     # {"jsonrpc":"2.0","id":1,"result":{}}
```

If they return the site instead, attach the routes in the dashboard
(Workers → telperion-mcp → Settings → Domains & Routes) and check the zone
name in `wrangler.mcp.toml`.

## Local rehearsal

```sh
npx wrangler dev -c workers/mcp/wrangler.mcp.toml --port 8787   # relay on localhost:8787
npm run dev                                                      # Studio; AI Fit uses localhost:8787
claude mcp add --transport http telperion-local http://localhost:8787/mcp
```

Start a live session in Studio's AI Fit tab and give the code to the agent.
`wrangler dev` rewrites the request host to the first route's host, so the
Worker's own `wsUrl` names production; Studio ignores it and connects to the
relay it called. The Vitest suite (`workers/mcp/mcp.test.ts`) runs the Worker,
the object and Studio's client together in Node without workerd.

## Connecting an AI client

| Client | Add the server |
|---|---|
| Claude.ai | Settings → Connectors → Add custom connector, URL above |
| ChatGPT | Settings → Apps & Connectors → Advanced → Developer mode → Create, no authentication |
| Claude Code | `claude mcp add --transport http telperion https://telperion.killenberger.com/mcp` |
| Codex | `[mcp_servers.telperion]` with `url = "https://telperion.killenberger.com/mcp"` in `~/.codex/config.toml` |
| Cursor | Settings → MCP → Add, `{"url": "https://telperion.killenberger.com/mcp"}` |

The menu paths above are the clients' own and may move; they were not
exercised against a deployed relay.
