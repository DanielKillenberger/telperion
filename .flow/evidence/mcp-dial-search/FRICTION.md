# Friction: mcp-dial-search

## 16 Dec 2026: the gate ran the whole Rust workspace for a TypeScript-only change

Closing the build with `telperion-heavy 8 --threads 4 -- python3 scripts/gate.py` at e3dacd216. The diff touches `apps/studio/fit/`, `workers/mcp/`, one doc and `.flow/`; nothing under `crates/`, `src/`, `Cargo.toml` or `Cargo.lock`. The delegation worktree was new, so `target/gate/receipts/` was empty and every suite ran: build and listing 126 s, the test run 432 s (1,355 tests), core without geometry 88 s, node 149 s, about 13 minutes of desk time where the node suite and package check alone take about 3.

It then failed on `rust-render`: seven GPU tests this change cannot reach (list in RESULT.md, "Local gate"). CI's Tests workflow passed on the base a7928f304 and does not run them.

Cost: about 13 minutes of wall time and the desk's 8 GB slot, plus the read of the failure.

What would have removed it: receipts a new worktree can read (a shared receipts directory keyed as now, or seeding `target/gate/receipts/` when a worktree is made), so a suite whose key is already green on the base is skipped there too.
