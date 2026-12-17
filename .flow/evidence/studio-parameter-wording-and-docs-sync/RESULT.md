# Studio parameter wording and docs sync: result

Measured on 17 Dec 2026, on `feat/studio-parameter-wording-and-docs-sync` based on `ef5b4b354` (#268).

## Audit

`grep -rniE '\bdials?\b' apps/studio README.md` found two strings a user sees:

| Where | Before | After |
|---|---|---|
| `apps/studio/LookControls.tsx`, the look panel's status line | "the dials have moved off the look and the preset" | "the parameters have moved off …" |
| `README.md`, field package paragraph | "the voxelizer's dials" | "the voxelizer's parameters" |

Every other hit was left as it is, because none of them shows in the UI: component and file names (`Dials`, `AgeDial`, `dials.tsx`), CSS classes (`.dial`, `.cp-dial`), code comments, and `dialog`. Studio has no about or help page that lists features, and its meta description is still accurate.

## Checks

| Command | Result |
|---|---|
| `npm run typecheck` (after `npm run wasm:build`) | exit 0 |
| `npm test` | 58 files, 652 tests passed |
| `npm run site:build` | exit 0 |
| `npx vitest run apps/studio/studio.test.ts` | 35 passed; the new look panel test fails on the old wording and passes on the new |

## Live check

Inconclusive. Studio was served on `npm run dev`'s Vite config with a local look overlay (`?look=…&species=oregon-white-oak`). The MergeFoundry session browser has no WebGPU adapter, so Studio stopped at its "WebGPU couldn't access your graphics processor" page before drawing the look panel. The server-rendered test above checks the panel's markup.

## Doc facts and their sources

Each CHANGELOG entry was checked against the merged squash commit, the spec in `.flow/specs/`, and the evidence it cites. Corrections made along the way:

- **#259:** retired 75 rows, not 80 (`retire-80-dead-legacy-rows/AUDIT.md`: 476 → 401 rows, −15,585 Wasm bytes).
- **#257:** the MCP tools ship as `search_parameters` and `get_parameters`.
- **#256:** grow-in on the 80-year oak went from 33.3 to 57.2 FPS (`studio-decoupled-growth-fps/RESULT.md`).
