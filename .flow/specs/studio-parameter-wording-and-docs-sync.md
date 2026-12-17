---
id: studio-parameter-wording-and-docs-sync
title: Studio parameter wording and public docs sync
---

## Goal

The owner's rule (Daniel): "Dials is what it would be in a graphics interface of a template stupid engine like Speedtree or whatever, but it's not a dial — they are parameters to one continuous botanical function." Studio's visible copy and the README must say "parameters". The README and CHANGELOG must also describe the upgrades merged from #255 to #268, in the repository's plain technical style. This spec follows `mcp-dial-search` (#257), which renamed the MCP tools.

## Acceptance Criteria

- **R1:** Studio text a user can see or hear (labels, `aria-label`, titles, placeholders, headings, notes, status lines) never says "dial" or "dials". The look panel's status reads "drawn: neither; the parameters have moved off the look and the preset". A Studio render test asserts it.
- **R2:** `README.md` says "the voxelizer's parameters" where it said "the voxelizer's dials".
- **R3:** `README.md` describes, briefly, basitony (#255), Studio worker growth (#256), `search_parameters` / `get_parameters` (#257), `crownArrest` (#258), the amphora profile (#263), bough knuckles and tufts (#265), junction fillets with bark blending and vascular handoff (#266), and burls and folds (#268). The README already described #260, #261/#264 and #262.
- **R4:** `CHANGELOG.md` gains an `Unreleased` section with an entry for each of #255 to #268. Each entry is checked against the merged commit, spec or evidence it cites. #259 states the real count: 75 rows retired, 476 → 401.
- **R5:** `npm run typecheck`, `npm test` and `npm run site:build` pass.

## Boundaries

- Identifiers, CSS classes (`.dial`, `.cp-dial`), file names (`dials.tsx`), component names (`Dials`, `AgeDial`), code comments, and HTML `<dialog>` stay as they are. Changing them would risk visual or API regressions and gives the user nothing.
- Public API and MCP field names such as `dials_checked` stay, for compatibility (#257).
- No changes under `crates/**`, `scripts/demo/**`, `docs/demo/**` or `workers/**`.
- The changelog entries for merges between #221 and #254 are out of scope.

## Decision Context

- The audit (`grep -rniE '\bdials?\b' apps/studio README.md`) found one string a user can see: `LookControls.tsx`'s status line. Every other hit was an identifier, a class name, a comment or `dialog`.
- Studio has no about, landing or help page listing features. Its meta description ("Grow a tree from a seed … branch collars, bark ridges and foliage") is still accurate, so it was left as it is.
- The #259 squash title says 80 rows, but its audit (`.flow/evidence/retire-80-dead-legacy-rows/AUDIT.md`) retired 75 and kept 5 live writhe rows. The changelog uses 75.
- #257's commit text names `search_dials`; the shipped tools are `search_parameters` and `get_parameters` (`apps/studio/fit/mcp-tools.test.ts`). The docs use the shipped names.

Evidence: [RESULT.md](../evidence/studio-parameter-wording-and-docs-sync/RESULT.md).
