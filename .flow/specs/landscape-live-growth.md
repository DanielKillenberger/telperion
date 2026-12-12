---
id: landscape-live-growth
title: Display each tree’s annual growth as it completes
after: [landscape-visual-overhaul]
---

## Goal

The operator requested “iterating each tree for one step then the next one to really see it growing live”. This supersedes the six synchronized cohorts in the preceding spec’s R6. Keep the open-sky benchmark separate.

## Acceptance Criteria

- **R1:** Start at the first visible year. Dispatch one botanical year per active tree per pass. Each worker owns its sessions and uses the latest available summer crowns of up to eight neighbours within 25 m. Reuse mature neighbours without regrowing them.
- **R2:** Display each completed result in place within the frame’s approximately 4 ms packing budget. Bound outstanding work to two growth jobs per worker and pause dispatch when two results per worker are waiting. Do not hide results behind a whole-stand barrier. Keep identities and wind state stable, invalidate stale Hero data, and reclaim retired geometry automatically and at maturity without changing rendered pixels.
- **R3:** Reset workers, crowns, progress and renderer on Regrow. Show continuous progress and year, with telemetry for applied steps, sprouting and mature counts, ages, first arrival and compactions. Resume Hero refinement after maturity.
- **R4:** Pass the two guards, conformance, renderer library, forest, continuity, worker tests, typecheck and warning-free Wasm build. Prove motion and individual updates on the served page at 256 trees, inspect four replay stills and measure the 1,024-tree run through maturity. If it exceeds 180 seconds, identify the cost without skipping annual states.

## Implementation and evidence

The coordinator explicitly included arena compaction and individual Hero eviction in this follow-up. The GPU table updates an existing row when the tree id is already present. The three arenas append new geometry, then repack only live spans when retired bytes exceed both 24 MiB and the size of the remaining live geometry. The floor starts alongside saplings. The time budget is checked before each synchronous mesh upload, so an individual call or compaction can overrun it.

See [annual growth measurements](../evidence/landscape-visual-overhaul/RESULT.md#annual-growth--12-dec-2026) alongside the preceding baseline. The coordinator owns review, gate and publication.

## Friction

The first isolated worker test waited 111 seconds for unrelated release helpers, overlapping renderer work. The warm run used the existing build cache. A separate browser-only test project would remove the cold wait and is outside this integration. The live probe logs progress every five seconds so long growth runs can be distinguished from stalls. Observing worker messages directly avoided a Vite WebSocket error during test-only network interception. No server configuration change was needed.
