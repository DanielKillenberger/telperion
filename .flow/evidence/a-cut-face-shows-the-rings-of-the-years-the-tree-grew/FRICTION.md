# Friction

- 2026-12-27. Checking the Studio and hydrate test edits: this worktree has no `node_modules`, so no node test could run. The edits are unproved. An installed checkout would have removed it.
- 2026-12-27. Narrow render tests on the MacBook: three device tests fail by 1e-8 or less, on the base too. Cost a second run on the base to learn that. A tolerance judged on Apple's GPU would remove it.
- 2026-12-27. Shipped wood colours: few sources give measured colour, so most of the time went into fitting by eye against photographs. A table of measured CIELAB values for the shipped species would remove it.
- 2026-12-27. Fork cut on the new master: the wood shader of a cut tree passed the 50,000-expression compile ceiling (51,668), because the bark had grown since. Several rounds went into sharing the bark's lighting and looping its lookups; about 800 are left. A printed count per variant on every shader test run would show it coming.
- 2026-12-27. Photographs of axe cuts and breaks: Wikimedia Commons answered "too busy" for over an hour and Openverse stopped at its daily limit. About 40 minutes, mostly in the background. A folder of licensed photographs kept for all such work would remove it.
- 2026-12-27. A shell guard refused two harmless commands because a `>` inside a text pattern looked like a redirect. Two minutes each.
- 2026-12-27. Live browser check: every native shader check passed a line that Chrome refuses (`|` beside `<<` without brackets), and three review rounds missed it. About 15 minutes, and Studio cuts would have failed for everyone. A narrow check that puts every shader through the browser's compiler, or refuses such a line in `every_shader_parses_and_validates`, would remove it.
- 2026-12-27. The Studio cannot be served or type-checked on a Mac: two pairs of files differ only in case (`Sheet.tsx`/`sheet.ts`, `Report.tsx`/`report.ts`). Ten minutes for a page of my own. Renaming one of each pair would remove it.
