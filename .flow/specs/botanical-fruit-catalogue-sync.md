---
id: botanical-fruit-catalogue-sync
title: Integrate the reviewed fruit rows after both canopy extensions
after: [botanical-fruit-realism-r2]
---

## Goal

The host requested a rebase of e1c39e698 onto 03cec2999 after the
independent code and visual reviews passed. Keep the reviewed fruit
math, the new petal surface and the shared Wasm linker flags.

## Acceptance criteria

- Keep branchRosette and pinnaContinuation at 406 and 407. This
  supersedes the temporary allocation in the original fruit proposal.
  Append the five bloom rows at 408–412 and four material rows at
  413–416. Preserve the separate Bloom and Material validation ranks.
- Regenerate references, presets, catalogue digests and the shared
  HLSL mirror. Run the guards, focused tests, npm build, package
  ceilings and npm test. Verify the draft's 14 CI checks.
- Keep the PR unmerged for Daniel. The host scoped this round to
  integration and requested no new renders or model review.

See the [integration evidence](../evidence/botanical-fruit-maturation/RESULT.md#catalogue-integration).

## Package build decision

The first combined package exceeded the absolute Wasm ceiling by
13,172 bytes. The host approved testing a compiler setting on the
final package binding only. Keep native release settings, linker
flags and every budget. Try level 2 first, then size optimization
if headroom is below roughly 50 KB. Compare the raw and Brotli
sizes, all eleven preset buffer digests, build times, package tests
and dist. Report any runtime tradeoff to the host.
