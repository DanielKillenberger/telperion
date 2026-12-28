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
  The tools are below. `list_presets` without a `session_code` answers in the
  Worker; every other tool call goes to the tab named by `session_code`.
- `POST /api/mcp/sessions`: a code like `K7M4-Q2P9` (40 bits, Crockford base32)
  and a host token. Ten per address per minute (`CREATE_LIMIT`).
- `GET /api/mcp/sessions/:code/ws`: the tab's socket. The host token rides as
  the second WebSocket subprotocol after `telperion.v1`; the object keeps only
  its SHA-256.
- `POST /api/mcp/sessions/:code/judge` and `…/gap`: what only the Worker may do
  for a tab, with the host token as bearer, 2 MiB at most. `judge` asks the
  model for `check_tree`, once or twice, `gap` files an issue for `file_engine_gap`. The
  `Quota` object counts them: 10 judgements and 2 issues a day an address, 200
  and 20 in all.
- Limits: 64 KiB request body and tab reply, 256 KiB screenshot (dropped with a
  note), 25 s per call, session deleted by the object's alarm after 30 minutes
  without a call or connect. No KV, D1 or R2.

## Tools

The schemas are `workers/mcp/src/tools.ts`. The Worker handles
sessionless `list_presets` directly; the tab runs
the live Studio tools in `apps/studio/fit/mcp-tools.ts`, through the same Fit
session, row table and library validation as the page's own controls.

| Group | Tools |
|---|---|
| Inspect | `get_studio_state`, `list_presets(query?, include_community?)`, `search_parameters(query?, group?, changed_only?, active_only?, limit?)`, `get_parameters(filter?, offset?)`, `get_timeline` |
| Make | `begin_tree`, `start_tree(species, from, seen, fruit, …)`, `look_at_tree`, `tree_causes(faults)`, `improve_tree(why, moves, …)`, `finish_tree(stands, gaps, left, look?)` |
| Fit | `select_preset(id)`, `set_tree_basics(age?, seed?)`, `apply_patch(set, note?, source?, citations?)`, `revert_to_step(step)`, `add_research(notes?, sources?, citations?, replace?)`, `remove_research(url?, citation_path?, clear_notes?)` |
| Explore | `find_new_tree(mood?)`, `more_like_this(keep?)`, `go_further_out(direction?, keep?)`, `claim_tree(name, finder, confirm?)` |
| View | `set_view(view?, camera?)`, `set_scene(wind?, sun_elevation?, sun_azimuth?, sun_color?, sky_zenith?, sky_horizon?, ground_color?)`, `capture_view(view?, camera?)` |
| Publish | `set_tree_metadata`, `get_publish_payload`, `publish_to_library(confirm?)` |
| Check | `try_parameters(paths, draw?)`, `check_tree(kind, description?, sizes?, photographs?)`, `file_engine_gap(title, fault, severity, rows, missing, proposal, cause, organ, seeds, acceptance, values?, same_as?, confirm?)` |

- **The tree maker's tools** make the tree of a named species in a few looks.
  They are `docs/tree-maker.md` in the visitor's tab: the same library
  (`crates/telperion-maker`), compiled into a module that loads at the first
  of these calls (`crates/telperion-maker-wasm`, `apps/studio/maker/`). The AI
  brings what it knows of the plant with its sources, and its photographs stay
  with it. A call that takes longer than about 20 s answers `making`, and
  `look_at_tree` waits for the picture. Trees are grown in workers of their own,
  one for every core but two, or but an eighth of many, so the page stays usable and a
  hidden tab goes on. A phone, and a browser without WebGPU, is refused in
  plain words. `finish_tree` publishes nothing.
- **The starts** are nine shipped presets and ten accepted trees of the tree
  maker's folder, each with a reading of what every parameter does to it
  (`apps/studio/maker/starts/`, written by `scripts/tree-maker.sh --learn --ship
  apps/studio/maker/starts`). They are material for the solver: no list, page or library shows
  them as trees, and nothing tells a visitor they are accepted species. A
  reading names the engine it was made with. Another engine still makes trees
  from it, less surely, and the release check asks for new ones.
- **Taking over.** *Stop the AI and take over* in the AI Fit tab ends what the AI
  has under way and refuses every later edit until the visitor chooses *Let
  the AI go on*. The rule is in the page (`apps/studio/fit/reins.ts`), not in the
  relay: the AI may still read the tree, and is told why it cannot change it.
- **The explorer's tools** (`apps/studio/fit/explore-tools.ts`) follow the Explore page's own
  rules: the same candidates and moods, the same small and large steps, the same
  parts to keep and the same word on what is a tree. Each makes one timeline
  step. `go_further_out` names its direction, which the client passes again to go
  on; where the way ends it says `ended` and why. A search that outlasts a call
  answers `running`. `claim_tree` takes only a tree as it was found and goes
  the way of `publish_to_library`, so the human check stays the visitor's.
- **The tree check** is the repository's (`scripts/tree-check/README.md`) for
  a tree in Studio: the same measuring function (`species_metrics`, compiled
  into the render module), the same `rubric.md`, and the same plain rules
  (`workers/mcp/src/rules.ts`; `scripts/tree-check/cases.json` is run against
  both). The three tools run longer than a call may, so they answer
  `running` and are called again with the same input.
- `check_tree` measures three specimens, draws them whole and one close, and
  sends pictures, numbers and sources to one fixed model in a request of its
  own. That model never sees the conversation that made the tree. An
  imaginary tree is held to its description and to whether it could have
  grown. A second request, without pictures, then sorts the severe faults: for
  each the parameter moves worth trying, or the gap the engine seems to have,
  with the open issue that `file_engine_gap` filed for it (read when
  `GITHUB_TOKEN` is set). The server drops a move whose row does not exist or
  whose value is outside the bounds. Moves are untried and gaps unproven, and
  the reply says so. There is no verdict: `answer` is `judged`, or
  `not_judged` with the reason. It knows the gaps filed as issues, not the
  specs in the repository.
- `file_engine_gap` files only with tries the tab itself grew on the tree as it
  stands, the nearest of them drawn at both ends. Its text names one reason, in the words and under the
  headings of `.github/ISSUE_TEMPLATE/1-tree.yml` (`workers/mcp/src/form.ts`): `No setting for it` where a new
  parameter is proposed, `A setting stops too early` where one that exists is to reach further. A parameter
  that should act and changes nothing is answered as a `defect`, with the reason `A setting does the wrong
  thing` and a link to the form, filled in, which the person sends. The same link comes with the text where the
  server cannot file. What the link cannot hold is named, and copied from the text, or from `paste` for a defect. GitHub fills no choice from a link, so the reply says which reason to choose. One proposed parameter is one issue; another tree with the gap is
  a comment on it. The issue is public: the tool returns its text first and
  files it when called again with the code that came with the text. A new issue asks for the label
  `cannot be grown yet`, as people's own reports have it; GitHub leaves it off where the
  credential may not set labels. `docs/reports.md` says what happens to it. In a clone of the repository
  `scripts/tree-check/gap.py` writes a spec instead.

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

`wrangler.mcp.toml` declares the `StudioSession` and `Quota` Durable Objects
(SQLite classes, migrations `v1` and `v2`) and the `CREATE_LIMIT` rate-limit
binding. The deploy prints
the Worker's URL, `https://telperion-mcp.<account subdomain>.workers.dev`.
Check it:

```sh
MCP=https://telperion-mcp.<account subdomain>.workers.dev/mcp
curl -si "$MCP" | head -1                                          # HTTP/2 405
curl -s -X POST "$MCP" -H 'Content-Type: application/json' \
  -d '{"jsonrpc":"2.0","id":1,"method":"ping"}'                     # {"jsonrpc":"2.0","id":1,"result":{}}
```

### The judge and the filing

Two secrets switch them on. Without them `check_tree` returns the numbers and
says that nobody judged, and `file_engine_gap` returns the text to file by hand.

```sh
npx wrangler secret put JUDGE_KEY -c workers/mcp/wrangler.mcp.toml     # an Anthropic API key with a monthly limit of its own
npx wrangler secret put GITHUB_TOKEN -c workers/mcp/wrangler.mcp.toml  # fine-grained: this repository, Issues: read and write, nothing else
```

`JUDGE_MODEL` in `wrangler.mcp.toml` names the judge's model. The issues carry the
name of the account the token belongs to.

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

`GITHUB_API` and `JUDGE_API` point the Worker at stand-ins, so a rehearsal
files no issue and pays no model: `node workers/mcp/stand-ins.mjs` serves both
on port 8790, and `wrangler dev` takes `--var GITHUB_API:http://localhost:8790
--var JUDGE_API:http://localhost:8790 --var GITHUB_TOKEN:x --var JUDGE_KEY:x`.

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
