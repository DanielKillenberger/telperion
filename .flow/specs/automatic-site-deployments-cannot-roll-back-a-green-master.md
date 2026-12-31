---
id: automatic-site-deployments-cannot-roll-back-a-green-master
title: Automatic site deployments cannot roll back a green master
after: [ci-deploy-mcp-worker]
---

## Goal
Keep the production site and MCP relay on the newest tested master code when GitHub returns stale workflow results.

## Acceptance Criteria
- R1 [inferred] Replay the selector from deploy-site.yml offline with the observed stale result. Prove it fails before the change and passes after. Automatic checkout must be the successful triggering master push or a verified newer successful master push. Never deploy an older run over newer tested code, even on late completion or rerun. Refuse ambiguous or missing data before building.
- R2 [inferred] Exercise an out-of-order completion, a newer untested tip, bookkeeping-only pushes, missing and stale results and explicit manual dispatch. Keep Pages and MCP on the same SHA. Check workflow syntax and document the selection rule.
- R3 [inferred] Record local evidence under the spec. Host checks the actual checkout and live asset after the first approved automatic deployment.

## Boundaries
No changes to permissions, secrets, trigger eligibility, concurrency group, manual dispatch semantics, release, Tests, version, bindings or product. No deploy during development.

## Decision Context
31 Dec 2026. Tests 52894089745 passed at 3979d8cb1. Deploy 52894988741 selected and checked out dd3077c06, 98 commits behind. The first successful-run result was trusted without comparison. Standalone ancestry check failed with “FAIL selected predates trigger”. Production HTML and deployment 8744ebe1 both hashed to 5b61f90aed55fd1a523267dc673d07d74db5bf891a5ebe35c716764bb236d633. The API later returned 3979d8cb1. Why the API returned stale data is unknown.

## Open Questions
None.

## Evidence
[Offline reproduction and selection checks](../evidence/automatic-site-deployments-cannot-roll-back-a-green-master/RESULT.md). The host retains the live check after an approved merge.
