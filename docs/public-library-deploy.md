# Deploy the public library

Run Wrangler 4 from the repository root. Use Node 22.18+ for the scripts here, plus the [site build prerequisites](development.md#build-and-develop). The public site can still run on static hosting with eleven built-ins.

## Rehearse locally

```sh
npm ci
npm run site:build
npx wrangler@4 d1 migrations apply telperion-library --local
node scripts/library-seed.mjs > /tmp/telperion-seed.sql
npx wrangler@4 d1 execute telperion-library --local --file /tmp/telperion-seed.sql
npx wrangler@4 pages dev dist-site --binding LOCAL_DEV=true
```

Open the localhost address printed by Wrangler. Open an unnamed tree and choose Tree actions, then Claim this tree. Or filter Explore to Known species, change a tree in Shape and choose Add to library under Tree actions. Only loopback hosts with explicit LOCAL_DEV=true and no Turnstile secret skip verification.
Run `BROWSER_URL=http://localhost:8788 node tests/browser/public-library.mjs` with the local port and Playwright Chromium installed to walk the way through on a computer and a phone: changing a tree, the form, every refusal, the new tree in the library, its link opened elsewhere and its name reported there, and the empty and unreachable library. It needs WebGPU in headless Chromium and creates two local entries. `tests/browser/explore.mjs` does the same for claiming a find, and creates two more. `tests/browser/explore-further.mjs` goes on from a tree in every way the explorer has and creates nothing. `SHOTS=<dir>` keeps a picture of each step, and `MCP_URL=http://localhost:8787/mcp` with the relay running adds the AI client's way. That way ends in a human check, so build the site for it with Turnstile's test key: `VITE_TURNSTILE_SITE_KEY=1x00000000000000000000AA npm run site:build`.

Our own trees and published trees follow different rules:

- **Official trees** are the presets the deployed site ships. The API answers their names, summary, family, seed and age from `src/browser/presets.generated.ts` with the build's own core version and parameter revision, and a card's picture is drawn from the same presets, so a changed preset is in the library with the deploy that carries it. Nothing is run by hand. The stored row holds only the tree's place in the library: that it is listed, its tags and its date. Search still reads the stored name, and a new preset is listed once the seed below has added its row.
- **Published trees** are never rewritten. They are stored and returned as their maker sent them. Each is added under CC0 1.0, whoever sends it: `POST /api/trees` stores that licence when none is named, and answers 400 to another. A tree stored under another licence before 27 December 2026 keeps it.

Every reader opens a stored family through the core (`crates/telperion-core/src/params/saved.rs`): the pages by the renderer's module, the Pages function and the scripts by the package's `engine.open`. A release that adds a parameter row gives it an answer in `saved/older.rs`: the value that draws an older tree as it was. The core's tests open families stored by earlier releases and name a row without one.

## Gift trees

A gift is a one-time link, `/gift/<token>`, on which its recipient describes a tree in words, watches it grow, carves their face into its trunk and plants it in one of the valley's 16 reserved clearings, where `/landscape` grows it for every visitor. Nothing links to it; it is reached by the link or its QR code. Rehearse it on the local stack above:

```sh
npm run site:build
npx wrangler@4 d1 migrations apply telperion-library --local
npx wrangler@4 pages dev dist-site --binding LOCAL_DEV=true
npm run gift:mint                                   # prints the link and a QR code
npm run gift:mint -- --delete <gift id>             # removes a gift and its images
GIFT_URL=<link> GIFT_PHOTO=<portrait.jpg> GIFT_STILLS_DIR=/tmp/gift npm run test:gift   # the whole flow, headless WebGPU
```

A phone needs HTTPS, since browsers give WebGPU to secure pages only. Serve the LAN over Wrangler's self-signed certificate and accept its warning once on the phone:

```sh
npx wrangler@4 pages dev dist-site --binding LOCAL_DEV=true --ip 0.0.0.0 --local-protocol https
NODE_TLS_REJECT_UNAUTHORIZED=0 npm run gift:mint -- --server https://localhost:8788 --base https://<LAN address>:8788
```

D1 keeps only the gift token’s SHA-256. Each gift has 100 saved design changes. Choose how the designer connects before handing out the link.

- **CHNL Mode A.** Set the Pages secret `CHNL_PLATFORM_TOKEN` to the desk’s partner caller token (`pk_` prefix) and set `CHNL_PLATFORM_DESK` to its desk ID. Use the [gift runner configuration](gift-agent.md) with a dedicated Codex home, disabled console transcripts and no transcript sinks. Neither credential belongs in the site bundle. On the first prompt or Reconnect, `POST /api/gifts/:token/session` dispatches to `https://platform.chnl.dev/v1/sessions` with customer ID `gift:<id>` and a fixed summary. Pages returns the ready two-peer invite with `Cache-Control: no-store`. Never log response bodies or persist platform invites, including their fragments.
- **Direct channel.** Leave the platform token unset. To attach a two-peer CHNL invite to a gift, send `PATCH /api/admin/gifts/:id/channel` with the `ADMIN_TOKEN` bearer and JSON `{"channelUrl":"<invite>"}`. This stores the direct invite in D1 until cleared with `{"channelUrl":null}` or planted. Replace it after the channel closes. For a single browser visit, append `#chnl=<URL-encoded invite>` to a trusted gift link. This overrides session dispatch and the page removes the fragment from history. Treat the complete link as a secret.
- **Offline rehearsal.** With neither channel configured and `LOCAL_DEV=true`, the browser reads English and German keywords locally. Production returns 503 without a designer. A configured platform never silently falls back. Check desk access or pause state on 403, wait for quota on 429, check runner capacity on 503 and reconnect after a startup timeout on 504.

The browser sends words, current design rows and live MCP access over the encrypted CHNL socket. The runner replies with a `gift_design_update` for that request. After live edits the browser posts the final preset, age, seed and changed non-wood rows with the clue and revision to `/draft`. Without live edits it checks the returned design against the catalogue. Pages reconstructs and validates the family from the saved tree or a shipped preset. Saving the carving window costs no turn. Planting checks that the draft is still the one the page grew and tells the connected runner `gift_session_done`.

The photo stays in the browser. Only the 512 × 512 carving map (lossless WebP, at most 256 KiB) and a certificate snapshot (at most 512 KiB) reach R2 under `gifts/`. Both saving options are final. The default lists the gift in the public valley. Sending `inLandscape: false` in the plant details saves an unlisted Studio link only. Anyone with the link can view the tree and carving. Both options keep the reserved slot, so a 17th mint answers 409 until a gift is deleted.

In production, apply migrations `0002_gifts.sql` and `0003_gift_visibility.sql` in order with the remote command under Provision once before the deploy that carries it, and mint with the admin token (`--server https://<host> --token …`, or `GIFT_ADMIN_TOKEN`); where Access guards `/api/admin/*`, also set `CF_ACCESS_CLIENT_ID` and `CF_ACCESS_CLIENT_SECRET` to an Access service token.

## Rehearse and film a batch

Publishing is held to 5 an hour, so a batch needs one of two things the server checks itself. On a loopback host, add `--binding TELPERION_LOCAL_BATCH_PUBLISH=1` beside `LOCAL_DEV=true`: every publish from that machine, the Studio tab's and an MCP client's `publish_to_library` included, then skips Turnstile and the rate ledger. Anywhere else, send `Authorization: Bearer` with the admin token. Both still pass every validation, both size bounds and the storage caps. The flag does nothing on a host that is not loopback or without `LOCAL_DEV=true`, and a bearer that is not the token is refused 401.

```sh
npx wrangler@4 pages dev dist-site --binding LOCAL_DEV=true --binding TELPERION_LOCAL_BATCH_PUBLISH=1
npm run build
node scripts/mcp-seed-library.mjs rehearsal/ --delay-ms 120
node scripts/mcp-seed-library.mjs --reset-local
```

The script reads `.json` files (a submission, a Library row, or a bare family such as a tune iteration's `family.json`) and `.values` files, whose rows it applies over `--base` (`ordinary` unless given) because core's default family is not readable from JavaScript. It draws a missing portrait once and saves it as `<name>.webp` beside the file, so the filmed run only posts. `--synthetic 500` adds a seeded stress set of blends. `--reset-local` empties the community trees (`--include-official` the seeded ones too) through `DELETE /api/admin/trees`, which answers only on a loopback `LOCAL_DEV` host. Set `TELPERION_ADMIN_TOKEN` to send the token instead of relying on the flag. Skip the seed step above to start from `0 species`.

An open Library reads `GET /api/trees/summary` (`{ total, finds, latestCreatedAt, revision }`; `total` leaves the finds out) every 1.5 s while visible and fetches only newer cards with `since=`; the Explorer's Space Map reads families with `families=1`.

## Rehearse and film a live MCP session

```sh
node scripts/demo/start-rehearsal-studio.mjs --reset-db
node scripts/demo/render-codex-composite.mjs --rollout ~/.codex/sessions/<date>/rollout-<id>.jsonl \
  --browser /tmp/telperion-rehearsal/browser.mp4 --session /tmp/telperion-rehearsal/session.json --out ~/Videos/rehearsal.mp4
```

The first command builds the site for the hosted relay without Turnstile when `dist-site` is missing or stale, applies the migrations to `.demo-rehearsal-db/` (kept between runs; `--reset-db` wipes it), serves it with the batch-publish bindings above, opens Studio in a headless WebGPU Chromium, starts an AI Fit session and prints its code. It records the tab to `browser.mp4` at a wall-clock frame rate until Ctrl-C or `touch /tmp/telperion-rehearsal/stop`, and writes `session.json` beside it. The second replays the AI client's Codex rollout as a terminal beside that recording, both placed by wall clock; `--speed-map 0-120:1x,120-900:8x` runs stretches faster. A Codex session whose approval policy is `never` has `publish_to_library` refused before it reaches Studio ("MCP tool call requires approval"), so let that tool through in the client before filming. The species an AI authors from are the dossiers in `docs/demo/rehearsal-dossiers/`, checked by `node scripts/demo/dossiers.mjs`.

## Provision once

```sh
npx wrangler@4 login
npx wrangler@4 pages project create telperion --production-branch master
npx wrangler@4 d1 create telperion-library
npx wrangler@4 r2 bucket create telperion-thumbs
```

Skip creation for existing resources. Replace the zero database_id in wrangler.toml with the returned D1 UUID and commit it to master once the steps below are done; that switches CI to the functions deploy (Deploy from CI). Keep DB and THUMBS bound to the names shown. Use separate resources for preview environments. Apply and seed the production database explicitly.

```sh
npx wrangler@4 d1 migrations apply telperion-library --remote
node scripts/library-seed.mjs > /tmp/telperion-seed.sql
npx wrangler@4 d1 execute telperion-library --remote --file /tmp/telperion-seed.sql
```

The seed leaves existing IDs alone, which is enough: the library shows the shipped preset, not the values in an official row (above). It makes one exception: it deletes an official `ordinary` row an earlier seed added, since Ordinary is the engine's baseline and not a listed species. Create a Turnstile widget restricted to the public hostname. Protect /api/admin/* on every serving hostname with Cloudflare Access, allowing only moderators. Restrict or redirect alternative Pages domains. The function additionally requires an Authorization bearer token. At the prompts supply the widget secret and independent random values for the salt and admin token. Never put secrets in Vite variables, Git or Wrangler config.

```sh
npx wrangler@4 pages secret put TURNSTILE_SECRET --project-name telperion
npx wrangler@4 pages secret put IP_SALT --project-name telperion
npx wrangler@4 pages secret put ADMIN_TOKEN --project-name telperion
VITE_TURNSTILE_SITE_KEY='<public widget key>' npm run site:build
npx wrangler@4 pages deploy dist-site --project-name telperion --branch master
```

The last command is what CI runs on every master change (below); run it by hand only for a deploy outside CI. Leave LOCAL_DEV unset. To override limits, add string variables MAX_COMMUNITY_TREES and MAX_R2_BYTES in a top-level [vars] section before the first table in wrangler.toml. Defaults are 10,000 community entries and 1,073,741,824 bytes. Zero stops intake. Caps bound stored data, not request charges. Monitor D1 reads/writes, Workers and R2 operations and use edge rate controls for traffic spikes.

## Deploy from CI

`.github/workflows/deploy-site.yml` deploys the site to production (the `master` branch of Pages project `telperion`, serving telperion.killenberger.com) when a green Tests run on a push to master passes selection. It checks out the newest commit with a green run, never master's untested tip, builds it with `npm run site:build` and runs `npx wrangler@4 pages deploy dist-site --project-name telperion --branch master`. In both the static and the functions mode, it then deploys the MCP relay Worker `telperion-mcp` from the same commit with `npx wrangler@4 deploy -c workers/mcp/wrangler.mcp.toml` (`docs/remote-mcp-deploy.md`). One deploy runs at a time and none is cancelled mid-flight. To redeploy, run `gh workflow run deploy-site.yml -r master` (or another ref, which then becomes production).

Automatic selection walks master’s first parents from the current tip back to the
successful trigger. It accepts the first exact SHA with one successful Tests
push for this repository on master, including the trigger itself as proof.
A missing run is safe to skip only for changes confined to `.flow/specs/`,
which Tests excludes. Other missing runs, failures (possibly reruns), pending
runs, conflicting data or a trigger outside that history stop the job before
checkout. Inspect the named commit. Rerun only after a transient evidence
gap clears. For documentation outside `.flow/specs/` that Tests excludes,
no run will appear. Wait for a later green code push or obtain separate
authorization to deploy a verified commit manually. Manual dispatch uses
the dispatched SHA. Replay offline with
`bash scripts/test-deploy-site.sh`.

Add these in GitHub, Settings → Secrets and variables → Actions:

| Name | Kind | Value |
| --- | --- | --- |
| `CLOUDFLARE_API_TOKEN` | secret | An API token with Account → Cloudflare Pages → Edit, Account → Workers Scripts → Edit and Account → D1 → Edit (the functions deploy binds D1) |
| `CLOUDFLARE_ACCOUNT_ID` | secret | The Cloudflare account ID that owns project `telperion` |
| `VITE_TURNSTILE_SITE_KEY` | variable (optional) | The public Turnstile widget key; unset builds the site without it |

Without either secret the run fails before building, naming the missing one.

A push touching only paths the Tests workflow ignores (`docs/`, `.flow/` and Markdown, apart from the test inputs `tests.yml` lists) starts no Tests run and so deploys nothing; dispatch a redeploy if one is needed.

While `wrangler.toml` holds the all-zero `database_id`, the workflow copies `dist-site` to a directory with no `wrangler.toml` and no `functions/`, and deploys the static site alone. Once the provisioned D1 UUID replaces the zeros on master, the next deploy runs from the checkout, so Wrangler reads `wrangler.toml`'s D1 and R2 bindings and bundles `functions/`. Before committing that UUID, provision the database, bucket and Pages secrets as above and apply the migrations; the commit's deploy publishes the library API. Any other `database_id` value fails the run.

## Operate

GET /api/trees accepts q, tier, tag, limit (1–48) and the previous page's cursor. Finds, the trees claimed in the explorer, stand on a shelf of their own: only `tag=found-in-explorer` or a find's own mark returns them. POST gives a tree with that tag its mark, and answers 409 with the `id` of the tree that has it already; `library/claim.ts` says what counts as the same tree. GET /api/trees/:id returns decoded family_json and provenance_json. POST /api/trees takes UTF-8 JSON (X-Tree-Bytes gives its byte count, up to 32 KiB) immediately followed by one opaque VP8 WebP or one 8-bit JPEG (up to 60 KiB and 512 × 512; Safari writes no WebP), with X-Turnstile-Token. See apps/studio/Library.tsx for the fields. The service checks frame headers and dimensions. It refuses a common name, a scientific name or an author that holds a link or a character nobody can see (`library/names.ts`). A client-supplied image cannot prove what it depicts. Studio has no photo upload. Store references as URLs and notes.

A 201 includes the share URL. A 429 supplies Retry-After in seconds (5/hour, 20/day per salted IP hash). A 503 means storage is full or publishing is unavailable. A reservation consumes a rate slot even if R2 fails. After an interrupted write, inspect long-lived reserved rows and remove the corresponding R2 key before deleting the row. Never refund a reservation while the write might still run.

Moderate with DELETE /api/admin/trees/:id using an Access session plus Authorization: Bearer followed by the admin token. Retry a failed delete to finish cleanup. Existing immutable thumbnail caches can last one year. Official rows are protected. Deleting a tree deletes its reports.

Visitors report an offensive name with "Report this name" under Tree actions of a community tree. POST /api/trees/:id/report takes JSON with an optional `reason` (up to 300 characters) and X-Turnstile-Token. It passes the same human check and the same 5 an hour and 20 a day as a publication, counted apart, and one visitor's second report of a tree within a day counts once. A report stores the tree, the reason and the time, and hides nothing.

Read them with GET /api/admin/reports and the same credentials, the latest first: each reported tree's `id`, `common_name`, `scientific_name`, `author`, `count`, newest `reason` and `latest` time in milliseconds. Then delete the tree or leave it. A tree you leave stays in the list until its rows are deleted from `reports` in D1.

The table comes with `migrations/0004_reports.sql`, applied with the remote command under Provision once. Until then both routes answer 503 "Reports are not available yet" and everything else works.

After a generator change run the checker on a full JSON export (array of D1 rows) or the browse/detail URL. It prints JSON lines, exits nonzero for stale entries and never changes production. Investigate refusals before marking affected rows stale in D1. In a D1 export, leave out the official rows: their stored values are not what the library shows.

```sh
npm run build
node scripts/library-check.mjs https://telperion.killenberger.com/api/trees
node scripts/library-check.mjs "https://telperion.killenberger.com/api/trees?tag=found-in-explorer"
node scripts/library-check.mjs trees.json
```
