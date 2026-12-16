---
id: mcp-dial-search
title: MCP parameter search
after: [live-library-and-tree-space-map]
---

## Goal

Let an AI client find the right parameter rows in one call. In the live Astra 6.3 MCP rehearsal (owner, 16 Dec 2026) the client called `get_parameters` seven times in a row (`offset` 0, 60, … 360) on every species, because `filter` matched only a case-sensitive path fragment or an exact group name and could not answer "peeling bark" or "multi stem basal". Reading the table that way costs seven calls and 121 KB (measured below) before the first edit.

## Acceptance Criteria

- **R1 `search_parameters`.** A read-only MCP tool (`readOnlyHint: true`, `openWorldHint: false`) takes `session_code` and optional `query`, `group`, `changed_only`, `active_only` and `limit` (25 by default, 60 at most), and returns `{ total_matches, returned, groups: [{ name, count }], rows }`. Each row carries the `get_parameters` row's fields, `citation_required: true` under `/traits/wood/`, and a `score` when a query was given. `groups` counts every match, not only the rows returned.
- **R2 Matching.** Query words match, whatever their case, against the words of a row's path (split on `/` and camelCase, so `storageParenchyma` answers to `storage` and `parenchyma`), its group, meaning, unit and dormancy condition. Plural and participle endings and a shared beginning of four letters or more also match (`buttresses`, `peeling`). Rows answering to more of the query's words come first; among those, a word few rows answer to weighs more than one many do. The search names no species and no row: it reads the catalogue's metadata, plus a three-entry table of growth-habit words the catalogue words otherwise (`weep…`, `pendul…` to droop and hang; `transluc…` to transmission), each of whose targets a test holds to be a catalogue word.
- **R3 Filters.** `group` restricts to one parameter group, whatever its case. `changed_only` keeps rows whose value differs from the starting preset, the age and the seed among them. `active_only` drops a row when its catalogue dormancy condition holds on the current tree and the row values can settle it (`` `a` zero``, `` `a` off``, `` `a` or `b` zero``, `` `a` and `b` both zero``, alone or joined by ", or"); a condition in any other wording keeps its row.
- **R4 Refusals.** A query over 200 characters or 12 words (a repeated word counts each time), a query with no letter or digit, a `limit` outside 1 to 60, an unknown `group`, a non-boolean flag and any unknown field are each refused `bad-argument` by name before any row is read. No pattern is built from caller text.
- **R5 `get_parameters` stays compatible.** `get_parameters(session_code, filter?, offset?)` keeps its reply shape and paging. `filter` is now case-insensitive. One word matches a path or a group's name as before, and meanings are read only when no row matches that way, so a filter that found rows before finds the same rows now, plus those differing only in case. Several words must each match a row's path, group or meaning. The first unfiltered page also lists `groups` with their row counts. A filter over 200 characters is refused.
- **R6 Instructions and docs.** The MCP `INSTRUCTIONS` send a client to `search_parameters` first and tell it not to page `get_parameters` to find rows; they say that `select_preset` carries the earlier draft's names and research over and to call `set_tree_metadata` straight away on a new species. `docs/remote-mcp-deploy.md` lists eighteen tools.
- **R7 Proof.** Vitest covers at least ten real botanical queries by the row they must rank first or near first, the filters, every refusal, the `get_parameters` cases and the Worker round trip. `npm run typecheck`, `npm test`, `npm run build` with `node scripts/artifact-budgets.mjs`, and the site build pass. Cross-family review reaches SHIP.

## Boundaries

`apps/studio/fit/`, `workers/mcp/` and `docs/remote-mcp-deploy.md` only. No change to the catalogue, the generator, the renderer or a preset; no Worker deploy and no merge. The in-page Fit loop keeps its four tools and gains only the `get_parameters` filter change and the `citation_required` mark its rows now carry.

## Decision Context

Checked against origin/master a7928f30. The catalogue's mature rows number 393 in eight groups; a page is 60, so the whole table is seven calls.

[inferred] Rows are ordered by how many query words they answer to, then by score: the sum over query words of the best place the word stands in the row (key or label 8, the rest of the path 5, group 4, meaning 2, unit or dormancy 1), times 1 for the same word or stem, 0.6 for a shared beginning and 0.8 through the alias table, times the word's rarity `ln(1 + rows / rows answering)`. Without rarity "leaf translucency" ranked the six `leafBack*` colour rows above the transmission rows, since 134 rows answer to "leaf".

[inferred] The alias table exists because "weeping" and "translucency" appear nowhere in the catalogue (measured: no mature row's path or meaning holds `weep`, `pendul` or `transluc`); every other query the owner named ranks from catalogue words alone. It is a list of synonyms for catalogue words, not of rows, so a row the catalogue adds is found without touching it.

[inferred] `active_only` judges only the dormancy wordings a value can settle. The catalogue's `applies` is prose; "no age flowering" (26 rows) and "group off, no flowers or emission zero" name no single row and are left awake rather than guessed. On the opening tree it drops 129 of 393 rows.

[inferred] A one-word `get_parameters` filter reads meanings only as a fallback. Reading them always grew a one-word group filter (`size` from 4 rows to 25, `leaf` from 34 to 83), which is more pages for the callers the change must not disturb.

[inferred] `changed_only` compares the seed with the preset's own, so the opening tree (the beech at seed 1) lists `/skeleton/seed`. `get_studio_state`'s `changed_rows` leaves the seed out as it did before; that count is not changed here.

Owner, 16 Dec 2026, before merge: the rows are parameters of one continuous botanical function, never "dials", a template engine's knob. The tools are `search_parameters` and `get_parameters` (first built here as `search_dials`, and `get_dials` since the bridge shipped), the module is `apps/studio/fit/parameter-search.ts` with `searchParameters` and `getParameters`, and no tool title, description, instruction or error hint says dial. `get_dials` is renamed, not aliased, so a client holding the old name is refused "Unknown tool" until it lists the tools again; the Worker is not deployed, so no hosted client sees the change before that deploy. The in-page Fit loop's own tool takes the same name. [inferred] Left as they are: this spec's id and paths (an id is used once), `draft_engine_gap_issue`'s `dials_checked` field and its "Dials Audited" heading (another tool's input contract and output, not asked for), and the `tune dials` command.

`README.md` and the landing page name no MCP tool, so neither changes.

## Evidence

`.flow/evidence/mcp-dial-search/RESULT.md`.

## Open Questions

None.
