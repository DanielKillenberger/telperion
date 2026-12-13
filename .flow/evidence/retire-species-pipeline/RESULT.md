# Species pipeline retirement

Compared against `3cc8b1823260264d9d146cb1af5ee7b8a9d5736b` on 13 December 2026.

- All six pins compared equal with `cmp`. All ten distinct packet capability names remain under test. The eight preset tables, identity digests, capability implementation, geometry benchmark and package budgets have no diff.
- Both guard commands passed two checks each with one ignored each. The focused vocabulary test, Cargo format check, actionlint and repository search for retired crate, suite and catalogue command references passed.
- Built and packed before and after removal. Both archives have 21 identical paths. Per-member SHA-256 and mode comparison found differences only in README.md and package.json, which documented or defined the deleted commands. All 18 dist files and LICENSE match. The archive SHA-256 changed from `161d8c4d408f5eb0f627e9f6a4220c2429b1dfd48a0ff0012d9b8f8c9eb040f0` to `bdb38157938bded3e06affb5b12d3d8b44826b6e3f8357748638f38b44e3ca92`. The package build and artifact ceilings passed.
- Full gate on `370a70a12` ran 945 nextest cases in 240 seconds, with 824 passing, 121 failing and 52 skipped. Core passed 550, Wasm passed 11 and render passed 263. Only render failed. The RTX 3080 had 162 MiB free during one sample with 8,342 MiB allocated to unrelated training. 27 failures reported GPU memory exhaustion and 94 reported device loss. Training remained running.
- The live studio loaded the beech fixture on port 5251. The served look component showed the kept tree and revision, and the missing file returned the expected 404 with its path. Neither offered a retired command. Hardware rendering was inconclusive in both MergeFoundry and the headless render check because WebGPU could not obtain an adapter.
- The same full gate passed the core build without geometry (148 passed and four ignored), npm test (253 tests in 33 files) and typecheck. The final gate failure list contained only `rust-render`.
