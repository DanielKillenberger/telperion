---
id: the-desktop-stays-responsive-while-drawing-tests-run
title: The desktop stays responsive while drawing tests run
after: [the-gate-takes-the-card-in-parts]
---

## Goal

Daniel reported desktop stutter and 100% GPU use during 0.8.1 release verification on 31 Dec 2026. Keep work moving while reducing interference with interactive use.

## Acceptance Criteria

- **R1 [inferred]** Reproduce on representative existing drawing tests before changing anything. Attribute GPU bursts to individual tests or overlap using time-aligned measurements. Report device load distribution, sustained busy intervals, free VRAM and elapsed and processor time. Use passive presentation or frame delay observations where available without touching desktop settings or input. Utilization alone cannot prove smoothness.
- **R2 [inferred]** Compare baseline and candidate in repeated interleaved small runs under comparable conditions. First test avoiding overlap between expensive draws. Prefer deleting redundant work with evidence over delaying everything. Demonstrate reduced contention beyond run noise and report throughput cost. If no gain or only a proxy is measurable, state the gap and escalate before claiming success.
- **R3 [inferred]** Preserve tests, failures, counts, budgets, receipts and timing isolation. Check any change on the real gate with host clearance, including wall time versus baseline. No sleeps inside measured work or invalidating test comparisons.

## Boundaries

Drawing test tooling only. No changes to shipped code, workloads, visual quality, verification thresholds, power or desktop settings. No queue. No tests during the active release. Separate follow-up PR after the 0.8.1 candidate. No merge or deployment.

## Decision Context

scripts/gate.py runs two independent nextest partitions. .config/nextest.toml separates heavy and ordinary draws within each process. Cross-process contention is a hypothesis. A short live sample showed 4–64% utilization, insufficient to identify the source. No botanical changes. Host chose Astra 6.3 implementation, Opus 5.6 result review per Daniel. Record evidence in [.flow/evidence/the-desktop-stays-responsive-while-drawing-tests-run/RESULT.md](../../evidence/the-desktop-stays-responsive-while-drawing-tests-run/RESULT.md).

## Open Questions

None for diagnosis. Host to decide the measured tradeoff before wider changes.
