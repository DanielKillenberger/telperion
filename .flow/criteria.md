# Global acceptance criteria

Standing, project-wide acceptance criteria. One bullet per criterion. Spec
completion review judges each against the whole spec's implementation
(met / violated / not-applicable) and records the verdicts in the review
receipt. Absence of criteria, or of this file, changes nothing.

## Grammar

Each active criterion is a single markdown bullet:

```
- **G<N>:** <criterion prose>
```

Each bullet starts at the beginning of a line - indented or nested bullets are
ignored by the parser. Ids must be unique; gaps are allowed (deleting G2 leaves
G1, G3). Optional
scope hints live in the prose itself (e.g. `(scope: src/api/**)`). G-ids are
stable identity - do not renumber (same rule as spec R-IDs).

## Active Criteria

- **G1:** Any change touching `harness/`, `crates/telperion-render/src/web/`, or forest streaming/LOD runs live headless browser verification on the affected page (`index.html` via `npm run test:render`, `landscape.html` via `npm run test:landscape`; `docs/gpu-tests.md`, "Live harness proof") before handoff or PR; native `forest_flythrough` and `npm run render:build` do not substitute for the browser page. (scope: harness/**, crates/telperion-render/src/web/**, crates/telperion-render/src/forest/**)
- **G2:** Streaming/pool mutations on a hot camera path (slot promotion, eviction, wind/table sync) must do `O(changed)` GPU uploads, never re-upload all resident slots on a single-slot change, and must be tested via `add_tree_streaming` (not only synchronous `add_tree_with_recipe`). (scope: crates/telperion-render/src/forest/**)
- **G3:** LOD/detail transitions must be continuous in screen-space distance (`norm_px`), never an arrival-triggered jump to full detail across mid-ground trees, and must be verified both in motion and immediately after camera stop. (scope: crates/telperion-render/src/forest/**)
