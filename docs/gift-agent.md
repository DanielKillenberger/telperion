# Gift tree Agent Desk

Use **Mode A** for a fresh two-peer chnl.dev channel per session. The gift page
calls `POST /api/gifts/:token/session`. Pages checks the gift and remaining
turns, then calls `POST /v1/sessions` with its partner token, desk and an opaque
customer ID derived from the gift ID. The runner opens the channel and the page
joins it. Only the page needs the invite. Keep gift URLs, invite fragments,
authorization headers and session responses out of logs, traces and screenshots.

The runner starts Codex (gpt-6.3-astra) for each turn. The browser hosts
Studio tools on its WebGPU canvas. Codex sees the recipient’s words, recent
wishes and tree captures. The face step closes the relay before photo selection.
Keep console transcripts disabled with `--no-console-transcripts` and leave
runner transcript sinks unset. Decrypted turns contain the live session code.
Use a dedicated authenticated Codex home readable only by the runner account.
Pass its absolute path inside `--harness-cmd`. The runner strips environment
variables and replaces HOME. Use `--codex-bin` and `--model` there to override
the executable and model, or `--offline` for English and German keywords.

When invoking the handler directly, the equivalent settings are
`GIFT_CODEX_HOME` (then `CODEX_HOME`), `GIFT_CODEX_BIN`, `GIFT_CODEX_MODEL`
and `GIFT_DESIGNER_MODE=offline`. Additional HTTPS endpoints require exact
comma-separated `GIFT_ALLOWED_MCP_URLS` entries ending in `/mcp`.
Loopback HTTP requires `--allow-local-mcp` or `ALLOW_LOCAL_MCP=1`.

Pages validates proposed changes and saves
the draft against its revision. A gift has 100 design turns across all sessions.
Planting is permanent.

## Try it without a runner

From the Telperion checkout, leave the platform token unset and use a fresh gift
without a manual channel. Use local D1 and R2.

```sh
npm ci
npm run site:build
npx wrangler@4 d1 migrations apply telperion-library --local
npx wrangler@4 pages dev dist-site --binding LOCAL_DEV=true
```

In another private terminal run `npm run gift:mint`. Open the one-time link on
localhost. Try “an old, wide maple with red leaves”, then “rosa”.
Check that the second turn keeps the maple. Try the carving and plant the test
tree. The certificate offers **Open your tree in Tree Studio**, **Find it in
the Valley Forest**, and a copyable Studio link. Share the unlisted
`/tree/gift/<id>` URL instead of the redemption link. Anyone with that
URL can view the planted tree and portrait. Choose **Unlisted link only** before saving to keep the tree out of the public valley as well. This permanently locks the design and face, and the certificate omits the finder and clue. Either way, the gift stays out of the
Library and species lists. Changing parameters in Studio explores a local
variation and does not change the tree in the valley. Use **View carving**
for a close-up. Remove a local test gift with `npm run gift:mint -- --delete <gift-id>`.
The session response in this mode is `{"mode":"local_dev"}`. Never set
`LOCAL_DEV` on a deployed site.

## Prepare a static desk

Use Node 22 or newer. Run `npm ci` in the Telperion checkout on the runner host,
including dev dependencies. Keep the checkout available at a path without
whitespace. The runner splits its harness command on whitespace and starts each
turn from a private 0700 directory with a stripped environment.

Run the following in a private shell with tracing and automatic export disabled.
Keep the output file outside the repository. Each invocation generates a new pair
of independent 32-byte bearer tokens.

```sh
set +x
set +a
umask 077
setup=$(mktemp)
node scripts/gift-platform-setup.mjs > "$setup"
```

The file contains three sections and two commented launch commands with the
absolute handler path. Distribute each section only to its intended service.

| Destination | Values |
| --- | --- |
| Broker | `DESKS_CONFIG_JSON` with SHA-256 digests of both complete tokens, a 600-second peer join timeout and an 1800-second session lifetime |
| Telperion Pages | `CHNL_PLATFORM_DESK=desk_telperion_gift` and `CHNL_PLATFORM_TOKEN` (the `pk_` bearer) |
| Runner | `RUNNER_TOKEN` (the `rt_` bearer) |

Merge the desk into any existing static desk list, preserving the other desks.
Choose an ID unused by the broker registry, which takes precedence over static
configuration. If changing it, use the same ID in all three places. Keep the
tokens in the respective secret stores. Never commit them or pass them on the
command line. Delete the temporary file after provisioning with `rm "$setup"`.

## Rehearse Mode A locally

1. Set `CHNL_PLATFORM_DIR` to the absolute path of the private chnl-platform
   checkout. There, run `pnpm install --frozen-lockfile` and `pnpm build`.
   Place the broker assignment in `packages/broker/.dev.vars` and start
   `pnpm --filter @chnl-platform/broker exec wrangler dev --port 8790`.
2. Put the two Pages assignments in Telperion's `.dev.vars` and add
   `CHNL_PLATFORM_URL=http://127.0.0.1:8790`. Restart local Pages as above.
   `LOCAL_DEV=true` permits loopback minting. The partner token takes priority
   over offline design. The relay still needs internet access to chnl.dev.
3. From the Telperion root launch the runner in a separate shell with
   `RUNNER_TOKEN` loaded privately. Allow insecure WebSockets only for loopback.

```sh
ALLOW_INSECURE_WS=1 RUNNER_TOKEN="$RUNNER_TOKEN" \
  node "$CHNL_PLATFORM_DIR/packages/runner/dist/cli.js" \
  --no-console-transcripts --desk desk_telperion_gift --broker http://127.0.0.1:8790 \
  --harness-cmd "node $PWD/scripts/gift-turn-handler.mjs --codex-home /srv/gift/codex --allow-local-mcp"
```

Start the local MCP Worker on port 8787 using `npx wrangler dev -c workers/mcp/wrangler.mcp.toml`.
Wait for the connected notice, mint a new gift and repeat the two prompts.
A successful Mode A session has `mode: "chnl"` and a session ID. If startup
fails, check the desk ID, the token roles and runner availability. The server
does not silently switch a configured desk to offline design.

## Production

Follow [Library provisioning](public-library-deploy.md#provision-once) for D1,
R2, Access and the admin secret. Apply outstanding migrations with
`npx wrangler@4 d1 migrations apply telperion-library --remote` before the site
deploy. Use a separate pair of tokens for production.

* In chnl-platform run
  `pnpm --filter @chnl-platform/broker exec wrangler secret put DESKS_CONFIG_JSON`
  and supply the merged JSON value only at the prompt.
* In Telperion run `npx wrangler@4 pages secret put CHNL_PLATFORM_TOKEN --project-name telperion`
  and `npx wrangler@4 pages secret put CHNL_PLATFORM_DESK --project-name telperion`.
  Supply each value at its prompt. Leave `CHNL_PLATFORM_URL` unset for
  `https://platform.chnl.dev`. Deploy Pages with the updated bindings.
* Keep the runner online with its own environment secret. Use an installed
  `chnl-desk-runner` as below, or the built CLI command above with the HTTPS
  broker and without `ALLOW_INSECURE_WS`.

```sh
RUNNER_TOKEN="$RUNNER_TOKEN" chnl-desk-runner \
  --no-console-transcripts --desk desk_telperion_gift --broker https://platform.chnl.dev \
  --harness-cmd "node $PWD/scripts/gift-turn-handler.mjs --codex-home /srv/gift/codex"
```

With `GIFT_ADMIN_TOKEN` and, when required, `CF_ACCESS_CLIENT_ID` and
`CF_ACCESS_CLIENT_SECRET` in the minting environment, use
`npm run gift:mint -- --server https://<site-host>` in a private terminal.
Keep the redemption QR private. Use a disposable gift for smoke testing.

## Manual channel for one gift

When the platform token is absent, an admin can attach an already open
two-peer relay invite from a compatible designer. Send an authenticated
`PATCH /api/admin/gifts/:id/channel` with `Authorization: Bearer <ADMIN_TOKEN>`,
the site's Access headers if required, and a JSON body
`{"channelUrl":"https://chnl.dev/<channel>#<key>"}`. Use the gift ID from
minting. A successful update returns 204. This stores the invite in D1. Replace
it if it expires or clear it with `{"channelUrl":null}`. The next session
uses the attached channel before trying local development. Without any of
these modes, session creation returns 503.

## Turn protocol

The page sends encrypted JSON text of type `gift_design_request` with
`requestId`, `words`, current `species`, `age`, `seed`, `rows`, `ageRange` and
`speciesOptions`, plus `mcp: { url, sessionCode }` for the live relay. A manual designer replies with JSON text like this, using
the incoming request ID and only the parameters it wants to change.

```json
{
  "type": "gift_design_update",
  "requestId": "<request-id>",
  "species": "japanese-maple",
  "rows": [{ "path": "/bloom/flowering", "value": 0.7 }],
  "reply": "Your maple is in bloom.",
  "clue": "Look for a flowering maple where the valley bends."
}
```

The runner wraps this text in the string field `reply` on stdout. Each
invocation reads the latest request in `incoming_messages` on stdin.
On `{"type":"gift_session_done"}` the handler returns a `finish` decision
with outcome `resolved` and symptom `gift_planted`. Only the gift API can
commit a planting.

## Print a gift and check a portrait

Build the field package once with `npm run build`. Mint to a new private
path with `npm run gift:mint -- --out /tmp/card.svg` or use an `.html`
extension for the print page. Print on A6 at actual size. The QR centres
share a three by three grid with the spruce. Test the printed card with
the recipient’s camera before handing it over, since the branches cross
the usual white margin. Each mint reserves
a different clearing. The card and terminal QR contain the redemption link.
Use `--server` for the API origin and `--base` for the recipient-facing
HTTPS site if the origins differ. Run `node --test scripts/test-gift-card.mjs`
to decode both printable formats without minting a live gift.

The Face step loads a same-origin MediaPipe model and Wasm runtime.
Choose a clear portrait with one face, roughly facing the camera. Drag and
zoom to reframe the alignment. The original stays local. The processed
relief and rendered postcard may be recognizable. Anyone with the Studio link can view the carving even when public planting is skipped.

For the scripted local check set `GIFT_URL` to a fresh local link and
`GIFT_PHOTO` to a portrait file, then run `npm run test:gift` in a private
shell. It plants that gift. Set `GIFT_PHONE_URL` to a second fresh link
and optionally `GIFT_PHONE_PHOTO` to a different portrait to check phone
layouts. The script plants both gifts and opens their Studio links. Keep `GIFT_STILLS_DIR` in the ignored evidence directory.
