---
id: a-landscape-timeout-reports-growth-progress
title: A landscape timeout reports growth progress
---

## Goal

Make a failed desktop readiness check explain where growth got to, using the counters the page already exposes.

## Acceptance Criteria

- On a readiness timeout in tests/browser/landscape.mjs, report the latest available simulated and presented updates, total, mature trees, uploads and skipped frames. Include a previous sample or delta where available to distinguish ongoing progress. Keep missing data explicit.
- Preserve the original exception and exit status even if metrics cannot be read. Test with a short deterministic fixture covering progress, no progress and unavailable metrics. Keep success and adapter handling unchanged.

## Boundaries

Test harness only. No new product telemetry, no extra browser launches for the measurement, no change to 180 s deadlines, sampling cadence, workloads or assertions.

## Decision Context

31 Dec 2026. The standalone 256-tree test timed out without counters. In the #625 paired diagnostic, both builds had simulated 7,787 of 10,120 steps and were still advancing. The benchmark loader has a separate path. Astra implements the diagnostic and Opus checks the reported outcome.

## Open Questions

None.

## Evidence

[Six focused fixtures](../evidence/a-landscape-timeout-reports-growth-progress/RESULT.md) cover the timeout diagnostic. The host confirmed that the annual update target stays null because only the local growth loop knows the sum of tree horizons. Frame totals and simulated, applied and presented steps remain separate.

## Friction

Tracing the target cost about one minute. The host resolved the ambiguity by specifying null when the target is unavailable. No telemetry change is needed.
