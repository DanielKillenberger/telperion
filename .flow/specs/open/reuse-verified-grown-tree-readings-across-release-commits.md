---
id: reuse-verified-grown-tree-readings-across-release-commits
title: Reuse verified grown tree readings across release commits
after: [the-grown-tree-release-checks-finish-sooner]
---

## Goal

Find the hidden 10× improvement in the build or validation pipeline. Implement it and prove it. For future releases, avoid redrawing equivalent grown trees across commits while retaining a verdict for the exact candidate.

## Acceptance Criteria

- **R1** Accept a prior measurement only with verified identical browser inputs, binaries, environment and per-reading settings. Verify what is built and served, including modules, workers, Wasm, dependencies, toolchain, browser executable and launch arguments, backend, adapter, driver, tree, seed and views. Missing, changed or unverifiable identity requires fresh measurement or an explicit failure. No reuse across backends.
- **R2 [inferred]** Keep original draw SHA and evidence intact. Report the checked SHA, source SHA, fresh and reused counts and reasons. Validate integrity and provenance, clean checkout and stable inputs through completion. Reject legacy data without proof. Reapply all current error checks and judgments, including complete ordered coverage of seven cases × ten seeds × two backends. No copying observations to pass them off as new.
- **R3 [inferred]** Exercise the actual runner with an unrelated change and a change to each relevant input class. Include incomplete or corrupted data, mid-run edits, nonfinite readings, device loss and previously failed bounds. Prove equivalence against fresh results and failure propagation. Preserve existing same-head resume and unrelated release gates.
- **R4 [inferred]** Before implementation freeze the paired repeat benchmark with the host. Measure both complete grown stages including setup, identity checking and judgment on equivalent distinct clean commits against the previous behavior. Target ≤10% of matched elapsed time. Report cold cost, initial evidence creation, partial misses, CPU, GPU, disk, median and spread separately. No throughput claim from synthetic fixtures. Document use and limits, link evidence under this spec and obtain independent Opus result review.

## Boundaries

Future releases only. Do not alter #634, its validation, historical evidence, drawing receipts, generator, renderer, release budgets or deployment rules. Retain all coverage and thresholds. Local trusted storage only. No new service, shared target or GPU concurrency. Host schedules heavy work. No merge or publication authority.

## Decision Context

Daniel approved verified reuse on 31 Dec 2026. This supersedes the same-commit-only rule in R3 of the-grown-trees-steps-are-measured-in-parts-of-ten-minutes and the subsequent grown-tree harness work only for equivalent inputs proven under R1–R3. Build on the final harness from the-grown-tree-release-checks-finish-sooner. The offline experiment in 31de52dde showed 140 misses for 88b26cb5e → 677392a7d despite unchanged Three inputs. Those historical readings lack the stronger proof. The original two stages took 102.4 minutes. Preserve exact-head release verification. Host directs Astra 6.3 and Opus 5.6.

## Open Questions

None.
