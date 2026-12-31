---
id: telperion-0-8-1
title: Telperion 0.8.1
after: [release-0-8-0-is-rehearsed]
---

## Goal

Prepare Telperion 0.8.1 for Daniel's approval in a separate release PR. No release action is approved.

## Acceptance Criteria

- **R1 [inferred]** Verify npm latest and its matching tag, inventory all changes through the candidate and distinguish package, native, site and internal changes. Record compatibility, risks, applicable checks and QA coverage per change. Recheck on any baseline or head change.
- **R2 [inferred]** Update the patch version, lockfile and release notes following repository conventions. Preserve unreleased entries, scope performance claims to the paired native study and disclose collider limits and cut costs. Check packed metadata and consumer examples. Do not attribute faster local compilation to npm.
- **R3 [inferred]** Record exact-head proof, npm run release:check, applicable drawing gate, GitHub Tests and independent Opus 5.6 verdict covering the delta. Link .flow/evidence/telperion-0-8-1/RESULT.md. Present the candidate and outstanding gaps for approval.

## Boundaries

Prepare only. No merge, publication, tag, deployment, release workflow dispatch or announcements. No changes to product behavior, test thresholds or verification policy. Escalate stale assets or failures to host. No concurrent heavy jobs or shared targets.

## Decision Context

Daniel requested preparation on 31 Dec 2026. npm latest and master package version both read 0.8.0. Changes include #623, #615, #631 and site, documentation and workflow changes. The separate tooling PR has its own merge and deployment consent. Host selected Astra 6.3 for preparation and Opus 5.6 for result review per Daniel. No change to botanical causes, growth or seed behavior in this packaging work.

## Open Questions

Daniel decides release approval after seeing the candidate.

## Evidence

[Release inventory, package checks and outstanding gates](../evidence/telperion-0-8-1/RESULT.md). The host records final checks and independent QA against the clean candidate. Filing this spec grants no release approval.
