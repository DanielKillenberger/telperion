---
id: ci-cd-pages-deploy
title: Deploy the site to Cloudflare Pages from CI
after: [public-tree-library]
---

## Goal

The operator asked that merging to master ships the site to production ("we should have CI/CD to ship to prod as we merge to master"). Master's latest green commit then reaches telperion.killenberger.com without a hand deploy.

## Acceptance Criteria

- **R1** `.github/workflows/deploy-site.yml` runs on a completed Tests run on master only when it succeeded, came from a push and from this repository, and checks out that run's `head_sha`. It also runs on dispatch, deploying the dispatched commit. One concurrency group `deploy-site` never cancels a deploy in progress.
- **R2** It sets up Rust, wasm-bindgen and Node as the Tests node job does, runs `npm ci` and `npm run site:build` with the optional variable `VITE_TURNSTILE_SITE_KEY`, and deploys with `npx wrangler@4 pages deploy dist-site --project-name telperion --branch master`.
- **R3** A missing `CLOUDFLARE_API_TOKEN` or `CLOUDFLARE_ACCOUNT_ID` fails the run before the build, naming both required secrets.
- **R4** While `wrangler.toml` holds the all-zero D1 `database_id`, the static `dist-site` deploys from a directory with no `wrangler.toml` and no `functions/`; a real UUID deploys from the checkout with both; any other value fails. `docs/public-library-deploy.md` documents the workflow, the secrets and variable, and this transition.
- **R5** [inferred] The job runs only in `DanielKillenberger/telperion`, so a fork's master pushes do not fail on missing secrets.

[Result](../evidence/ci-cd-pages-deploy/RESULT.md)

## Boundaries

No package version, `CHANGELOG.md`, Tests workflow or `wrangler.toml` change. Provisioning D1, R2, Turnstile and the GitHub secrets stays with the owner.

## Decision Context

- Following `release.yml`, the deploy reads the tested commit from `workflow_run`, so a deploy never races master's tip.
- A push touching only paths `tests.yml` ignores (`docs/`, `.flow/`, Markdown, apart from the test inputs it lists) starts no Tests run and so no deploy; such changes do not alter the site, and a dispatch covers the exception.
- A deploy waiting in the concurrency group is replaced by a newer one, whose commit contains it, so production converges on the latest green commit rather than replaying each one (review round 1, S1 declined). The group sits on the job, so a Tests run that failed skips the job before entering it and never evicts a pending green deploy (review round 2, S1 fixed).
- The Cloudflare secrets reach only the secret check and the deploy step, never `npm ci` or the build (review round 1, S2).
- Mode detection reads the committed `database_id`, so committing the provisioned UUID is the one switch from static to functions deploys. Wrangler searches the working directory and its parents for `wrangler.toml` and `functions/`; `$RUNNER_TEMP` is outside the checkout, so the static deploy sees neither.
- The operator granted merge consent for this spec.

## Friction

- 13 Dec 2026: the local gate spent about 2.5 minutes building in a fresh MergeFoundry worktree, then failed its package check because the worktree had no `node_modules`. Disposition: local setup on the owner's machine (worktrees are created without `npm ci`), reported, not specced.
