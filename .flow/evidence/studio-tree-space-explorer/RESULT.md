# Studio Tree-Space Explorer

Reviewed code e09f44128854182a33568400a8af91353fcf295d, based on origin/master 3cc8b1823. The operator selected GF-Codex Astra for the visual build. Codex reviewed correctness, contracts and integration and reached SHIP on round three.

## Checks on 13 December 2026

- Both guards passed two tests each. Focused Vitest passed 45 tests. TypeScript passed.
- The full gate passed the package checks, 298 tests in 36 Vitest files and 148 tests without geometry (4 ignored). Nextest ran 1,338 with 1,270 passing, 68 failures in rust-render and 53 skipped. Frame allocation and device creation failed during GPU contention on a 10 GB RTX 3080 with approximately 250 MiB free. A repeat stopped when another job took the GPU and device requests failed again.
- The MergeFoundry browser showed the WebGPU help card. Standalone Chromium on the development page reported 43,265 foliage instances at the line midpoint and 67,026 in the three-tree centre at seed 1. The four captures at 1280×900 and 390×844 had zero measured horizontal overflow but blank canvas backgrounds. Discarded as visual proof. Subsequent hardware initialization failed with VK_ERROR_INITIALIZATION_FAILED. **Rendered proof remains inconclusive.**
- With a stub stage to check interactions separately, verified leaf → whole → leaf, arrow changes of 0.1 percentage point, pointer drag, identical presets, return without committing, transfer into Studio and restore of the last successful edit after simulated refusals. The canvas measured 468×227 at 844×390. At 375×667 its lower edge aligned with the drawer at y=291.

## Reproduction

Start Studio with `npm run dev`. Select Explore. Check the 50/50 oak and spruce and select 3-Tree Triangle to add birch. Drag toward C, check an inspector row, snap to B and take into Dials. Check the same controls at phone width. Hardware proof requires a free card.
