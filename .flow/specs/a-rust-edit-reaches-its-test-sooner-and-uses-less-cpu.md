---
id: a-rust-edit-reaches-its-test-sooner-and-uses-less-cpu
title: A Rust edit reaches its test sooner and uses less CPU
---

## Goal

Cut the time and CPU that developers and agents spend compiling Rust between edits. Daniel, 31 Dec 2026, asked for this work after discussing a 90% reduction in edit-to-test latency. Treat 90% as the target and report the actual gap.

## Acceptance Criteria

- **R1 [inferred]** Compare the normal cargo test --profile ci -p telperion-core --lib with the proposed development command on the same real narrow tests. Time a repeatable one-line semantic core edit through test completion after warming each build. Verify recompilation, identical nonzero test selection, pass counts and failure propagation. Use temporary edits only in isolated benchmark copies.
- **R2 [inferred]** Show a reduction outside noise in both elapsed time and aggregate user plus system CPU. Record at least three interleaved pairs, medians, ranges, host load, job limits, toolchain, cold setup and disk cost separately. Include a representative growth test to expose slower execution. Document reproduction and link .flow/evidence/a-rust-edit-reaches-its-test-sooner-and-uses-less-cpu/RESULT.md. Quantify remaining costs if short of 90%.
- **R3 [inferred]** Give developers a simple opt-in local command. Keep ordinary CI, required guards, release, benchmark and gate profiles and checks unchanged. No stale builds, test suppression, shared writable targets or global setup changes.

## Boundaries

Local tooling and docs only. No product code, consumer toolchain change, generator, renderer, GPU work, new queue or change to verification policy. Separate from the open merge gate speed work.

## Decision Context

Host chose Astra 6.3 for implementation and Opus 5.6 for independent result review per Daniel. No visual QA for tooling. Coordinate CPU windows with main session. The ci profile inherits release with LTO disabled and 16 codegen units. A previous loaded-machine trial suggested 97 to 50 seconds with incremental compilation, not a baseline here. First compare incremental compilation and a lighter local optimization profile with optimized dependencies. Prefer the simplest repeatable improvement. No botanical parameters or changes to growth or seed variation.

## Open Questions

None.

## Result

[Measured comparison and reproduction](../evidence/a-rust-edit-reaches-its-test-sooner-and-uses-less-cpu/RESULT.md).
Use `cargo core-test <filter>` for short core tests between edits.
Keep the existing commands for required checks and for measuring growth.
The host owns independent result QA and publication.

## Friction

- The initial wait for clearance lasted about nine minutes, partly used
  to prepare the comparison. Prearrange the quiet window next time.
- Two interrupted compiles lost 84 seconds of work plus preflight and
  clearance time. The second stop coincided with memory pressure.
  Agree on the host's swap and pressure signals and allow time for a
  restart when booking the window. This is local coordination.
