# ci-deploy-mcp-worker: result

`deploy-site.yml` now deploys the `telperion-mcp` Worker as the job's last step, after the Pages deploy, under the same gate, secret check and concurrency group.

| Criterion | Status | Evidence |
|---|---|---|
| R1 | met | Step `Deploy the MCP relay Worker telperion-mcp` in `.github/workflows/deploy-site.yml` |
| R2 | met | The secrets are set in that step's `env` only, as on the refusal and Pages steps |
| R3 | met (measured, 17 Dec 2026) | `npx --yes wrangler@4 deploy -c workers/mcp/wrangler.mcp.toml --dry-run --outdir /tmp/mcp-dry-run` with wrangler 4.175.0 in a worktree with no `node_modules`: `Total Upload: 179.70 KiB / gzip: 29.32 KiB`, bindings `SESSIONS` (Durable Object) and `CREATE_LIMIT` (rate limit), exit 0 |
| R4 | met (measured) | `mise x actionlint@1.7.12 shellcheck@0.11.0 -- actionlint .github/workflows/deploy-site.yml`: no findings |
| R5 | met | `docs/remote-mcp-deploy.md` "Deploy"; `docs/public-library-deploy.md` "Deploy from CI"; `CHANGELOG.md` Unreleased |
| R6 | met (measured) | `wrangler.toml` `database_id = "ee92a345-4f2c-4236-af92-b4703174c7a1"`; the workflow's mode regex selects functions mode; `npx wrangler@4 pages functions build --outdir /tmp/fn-build`: "Compiled Worker successfully"; remote `d1 migrations list`: "No migrations to apply" |

Not set: Pages production secrets `TURNSTILE_SECRET`, `IP_SALT`, `ADMIN_TOKEN` (`wrangler pages secret list` shows none); publishing returns 503 until they are set.

Not verified: a real deploy. It runs only on `master` after merge, and whether `CLOUDFLARE_API_TOKEN` carries Workers Scripts: Edit and D1: Edit shows on that first run.
