---
id: ci-deploy-mcp-worker
title: Deploy the MCP relay Worker from CI
after: [ci-cd-pages-deploy]
---

## Goal

The operator asked that every green `Tests` run on `master`, and every manual dispatch, deploy both the Pages site (`telperion.killenberger.com`) and the `telperion-mcp` Worker (`telperion-mcp.daniel-killenberger.workers.dev`, `workers/mcp/wrangler.mcp.toml`) with the same Cloudflare secrets. Until now the Worker was deployed by hand (`docs/remote-mcp-deploy.md`), so a merged relay change did not reach the live relay.

## Acceptance Criteria

- **R1:** `.github/workflows/deploy-site.yml` runs `npx --yes wrangler@4 deploy -c workers/mcp/wrangler.mcp.toml` under the existing job's `if:` gate, missing-secret refusal and `deploy-site` concurrency group, from the same commit as the site deploy.
- **R2:** `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` reach only the deploy steps, never the install or the build.
- **R3:** `wrangler deploy -c workers/mcp/wrangler.mcp.toml --dry-run` bundles with zero errors from a checkout with no `npm ci` and no build.
- **R4:** `actionlint` passes on `deploy-site.yml`.
- **R5:** `docs/remote-mcp-deploy.md` and `CHANGELOG.md` say the workflow deploys the Worker.
- **R6:** Root `wrangler.toml`'s `database_id` is the provisioned production D1 id `ee92a345-4f2c-4236-af92-b4703174c7a1` (parent instruction, 17 Dec 2026), with the `DB`, `telperion-library`, `THUMBS` and `telperion-thumbs` names unchanged, so `deploy-site.yml` takes its functions deploy (Pages + `functions/` + D1 + R2).

## Boundaries

- No change to the Worker, its bindings or its migrations.
- No Pages service binding or same-origin `/mcp` forwarding.
- No change to how `VITE_TELPERION_MCP_URL` is set.
- No Pages secrets set, no migration or seed run; those are operator steps (`docs/public-library-deploy.md`, "Provision once").

## Decision Context

- **A step, not a sibling job.** A final step in the existing `deploy` job inherits its gate, secret refusal and concurrency group without repeating them. A sibling job would have to copy all three. If the Pages deploy fails, the Worker step does not run; the next green run or a dispatch deploys both.
- **No build before the Worker.** The Worker's imports outside `workers/mcp/src` are `src/browser/presets.ts`, `src/browser/presets.generated.ts` and `src/browser/parameters.generated.ts` (both generated files are committed) and `apps/studio/fit/camera.ts`, whose only import is type-only. A dry-run in a checkout with no `node_modules` bundled 179.70 KiB with no error (measured, `RESULT.md`).
- **Functions mode preconditions (checked read-only with local wrangler, 17 Dec 2026).** D1 `telperion-library` exists with uuid `ee92a345-…`; `d1 migrations list --remote` reports nothing to apply; R2 `telperion-thumbs` exists (WEUR, empty); `wrangler pages functions build` compiles `functions/`. Pages project `telperion` has no production secrets: `TURNSTILE_SECRET`, `IP_SALT` and `ADMIN_TOKEN` are unset. `library/publish.ts` fails closed without them (publishing 503, admin refused), so browsing works and publishing stays off until an operator sets them. No test reads `wrangler.toml`; only the workflow's mode step does.
- **Token scope.** The existing token deploys Pages; a Worker deploy also needs Account → Workers Scripts: Edit, and the functions deploy D1 → Edit. Whether the stored secret carries it can only be seen on the first `master` run (unknown).
