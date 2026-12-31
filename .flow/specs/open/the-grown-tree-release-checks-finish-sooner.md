---
id: the-grown-tree-release-checks-finish-sooner
title: The grown tree release checks finish sooner
after: [the-grown-trees-steps-are-measured-in-parts-of-ten-minutes]
---

## Goal

Daniel, 31 Dec 2026, flagged the time spent verifying 0.8.1. Reduce time spent in the grown-tree three.js release checks. Rebuild the grown-tree validation harness from first principles on a separate branch. Daniel redirected compute from 0.8.1 to this work on 31 Dec 2026.

## Acceptance Criteria

- **R1 [inferred]** Inventory elapsed time by backend, tree and seed on 88b26cb5e. Profile generation, setup, rendering, readback and comparison separately on a small subset including the 40-year spruce. Separate cold work, saved readings and contention.
- **R2 [inferred]** Remove redundant work first. Verify a speedup beyond noise with interleaved quiet runs on both backends. Report medians, ranges, CPU, peak memory and desktop impact. Report full time when measured.
- **R3 [inferred]** Preserve all seven species and age cases, ten seeds each per backend, all views, steps, resolution, precision, error checks and assertions. Compare readings directly with the baseline. Verify failure propagation and isolation by input and commit.

- **R4 [inferred]** Primary target for an actual generator parameter change is under ten minutes combined wall time for WebGL and WebGPU, with all 140 readings fresh and zero saved-reading hits. Time full commands including builds, setup and judgment on the same resources. Pin a valid changed parameter that affects the measured trees, verify it reaches the built engine, and compare baseline and optimized on the same changed input. Keep original coverage and error detection. Report repeat gains separately. A faster subset or a cache hit does not meet this target. After a miss, profile the remaining dominant work and continue.

## Boundaries

Test harness only. No product changes, cross-backend image reuse, weakened checks, desktop settings, queues or parallel GPU jobs. Heavy work now by host assignment. No merge, deployment or release.

## Decision Context

tests/browser/three-steps.mjs and three-steps.page.mjs run 140 readings and tile high-resolution references. The first three 40-year spruce WebGL readings took 172, 69 and 72 seconds. Stage attribution remains unknown. No growth, parameter or seed changes. Astra 6.3 for implementation, Opus 5.6 for results per Daniel. Record proof under .flow/evidence/the-grown-tree-release-checks-finish-sooner/RESULT.md.

On 31 Dec 2026 the host froze the disposable spruce needle width edit from 1.50 to 1.51 mm against 677392a7d. Include the first rebuild. Measure growth, drawing, synchronization, transfers and comparison before selecting the replacement design. Keep 0.8.1 incomplete until verified.

31 Dec 2026 — Daniel requires the optimized harness in 0.8.1 before verification. Integrate the proven direct tile reducer and its tests from 2716168c9 into #634 and run the complete optimized checks on that candidate. Keep the broader R4 benchmark open independently. Exclude experimental branches from release verification. The first measured subset is one changed-width spruce seed with exact paired output. No whole-stage gain inferred.

## Open Questions

None for measurement.
