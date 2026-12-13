# ci-cd-pages-deploy result

Measured locally on 13 Dec 2026, before merge. A `workflow_run` workflow runs only from the default branch, so the first live run is the one after this PR merges.

- `mise x actionlint@1.7.12 shellcheck@0.11.0 -- actionlint`: every workflow passes, shellcheck included.
- `yaml.safe_load` parses `deploy-site.yml`.
- The secret step, run as written with bash: both empty → exit 1 naming both; only the account ID empty → exit 1 naming it; both set → exit 0.
- The mode step, run as written against `wrangler.toml` with three `database_id` values: all zeros → `dir=$RUNNER_TEMP/static` with `dist-site` copied there; `0123abcd-0000-4000-8000-00000000abcd` → `dir=$GITHUB_WORKSPACE`; `junk` → exit 1 naming the value.
- `npx wrangler@4 pages deploy --help` lists `--project-name` and `--branch`.

Not run: a real deploy (no Cloudflare credentials on this machine and none in the repository's secrets on 13 Dec 2026). Until the owner adds `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID`, each master deploy run fails at its first step by design.

## Gate

`telperion-heavy 8 --threads 4 -- python3 scripts/gate.py` at d4e7962ca failed in its package check before any test ran: this fresh worktree had no `node_modules` (`tsc: command not found`, `npm run build` exit 127). It was not rerun: `node scripts/ci-key.mjs` gives the same key for rust-core, rust-render, rust-wasm, rust-tune and node at the base 9d43e87ca and at the head, so the change reaches no gated suite. GitHub's Tests run on the PR is the confirming run.
