# Offline selection, 31 Dec 2026

R1. At 3f2fa4c50 the workflow returned
`deploys dd3077c06db91a96282aeed7e34bff8e2b6a58dd`.
Ancestry reported `FAIL selected predates trigger` (98 commits).
At c29c09a29 the fixture reported `FAIL incident expected 3979d8cb1e57cf12f86d863e6a6d9fe2eb4643dc`.
The fixed step returned `deploys 3979d8cb1e57cf12f86d863e6a6d9fe2eb4643dc`
and `PASS incident`. Only the observed SHA field was replayed.

R2. `bash scripts/test-deploy-site.sh` passed nine offline cases. The test
extracts the shell, mocks Git and gh, and checks checkout wiring. An old
trigger also picked 3979d8cb1. Missing, stale, unavailable, failed, untested
and unrelated evidence stopped selection. A spec-only tip was skipped and
dispatch kept its SHA. In a local bare clone, first parents began 3f2fa4c50,
7bde29abd, 3979d8cb1. The diff exclusion skipped 3f2fa4c50 and caught
3979d8cb1. actionlint 1.7.12 with shellcheck 0.11.0 passed deploy-site.yml.
Pages and MCP still share the single checkout.

Opus 5.6 QA passed at `1b0e78ec8e9060b765eee0334bc4de94cf73b81a`.
The host verified all nine cases, confirmed the repository is public and
found one successful master Tests push via the exact SHA query for
`3979d8cb1e57cf12f86d863e6a6d9fe2eb4643dc`.

R3. No deployment during development. Host to check the checkout SHA and
live asset after the first approved automatic deployment. A filtered history
clone and one lookup per inspected newer SHA add work. Missing evidence even
for documentation outside .flow/specs stops deployment conservatively.
