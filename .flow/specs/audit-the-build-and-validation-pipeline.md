---
id: audit-the-build-and-validation-pipeline
title: Audit the build and validation pipeline
---

## Goal

Audit the full build and validation pipeline for Daniel's 100× throughput goal, including current 0.8.1 release friction. Establish a baseline and reproducible measurement protocol before the optimization loop.

## Acceptance Criteria

- **R1 [inferred]** Map actual commands, triggers, dependencies, handoffs, caches, invalidation, retry/failure paths and consumers. Cover worktree provisioning and retirement, compilation, code generation, Rust, Wasm, TypeScript, packaging, browser and GPU checks, local and remote CI, QA and evidence, Unreal, release and deployment verification. Identify which stages block each type of change and what fault each check catches.
- **R2 [inferred]** Use repo measurements, real CI runs and representative recent agent work to quantify time, CPU, GPU, memory, storage, contention, duplicate work and wait separately. Include cold and incremental paths, invalidation across checkouts and safety of reuse. Name evidence, dates, sample size and gaps. Do not double count concurrent jobs. Distinguish 0.8.1 release-only work from routine edits.
- **R3 [inferred]** Propose a reproducible fixed mix of realistic verified changes per hour and stage measurements for host approval. Validate a known slower/faster pair and rejection of missing work or incorrect output before freezing. Record what cannot be measured. Rank plausible 10× opportunities by end-to-end contribution, limiting factors, evidence, required proof and risk. Distinguish recommendations from approved scope.
- **R4 [inferred]** Deliver the audit under .flow/evidence/audit-the-build-and-validation-pipeline/RESULT.md linked from this spec, with repeatable sources, independent Opus result review and a separate PR.

## Boundaries

Audit and measurement only. No behavior, gate or CI policy changes, new infrastructure, plugin installs or publication. No heavy work during release verification. Host allocates any benchmarks separately. No inspection of raw receipts, videos or frame sequences. Respect shared resources and worktree isolation.

## Decision Context

Daniel requested a full audit on 31 Dec 2026. The host chose Astra 6.3 for throughput and Opus 5.6 for independent results per Daniel. No product or botanical changes. Start with source and existing evidence. Do not delay 0.8.1.

## Open Questions

None for initial inventory.

## Evidence

[Inventory, workload and offline calibration](../evidence/audit-the-build-and-validation-pipeline/RESULT.md)

Opus 5.6 issued **SHIP** in round 2 at `cb8f7b7ad6c91db4ad0b773b11c3b865b69d5582`. Findings S1–S3 were resolved. The host reran the offline calibration and froze only the nine-case mix and scoring rules.

Replay still requires the actual fixtures, test manifests and raw per-test peak RSS measurements in KiB alongside elapsed times. All five drawing gate cases lack proof of compliance. The batch remains unscored. No live throughput or gain is claimed.

## Friction

No friction reports were found for this audit.
