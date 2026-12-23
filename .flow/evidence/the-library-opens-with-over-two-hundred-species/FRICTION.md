# Friction

- **2026-12-23, hydrating the 200.** The Studio's `hydrate` refused all of them: "Missing /material/innerBarkRed". The four inner bark rows of #311 have no default there. About 15 minutes to find and fill in my copies. A default of 0 in `hydrate` would have removed it. Sent to the parent; the add-your-own-tree builder has it.
- **2026-12-23, seasons.** `hydrate` stands every older family at midsummer, so spring flowers and autumn fruit were gone from the first pictures. About 30 minutes. The published rows now carry their own season.
- **2026-12-23, tune.** A tune session can start only from a preset, not from a family file, so 70 small changes were tried with the headless still and a small script, and checked with `tune check` afterwards. `tune init --family FILE` would have kept each step in tune's own ledger. About 10 minutes.
- **2026-12-23, measuring.** `species_measure` refuses 5 palms and yuccas (64, 173, 174, 176, 177) with "degenerate: foliage transform", though the still draws them. Their heights are missing. Not looked into further.
- **2026-12-23, my own mistakes.** One shell command waited on input for 10 minutes. A Wikipedia script asked page by page, hit the rate limit and saved nothing after 30 minutes; asking for 40 pages at once took 15 seconds.
- **2026-12-23, git.** `git fetch` over ssh failed because the key agent did not answer. Fetching the same repository over https worked.
- **2026-12-23, cleaning up.** The command guard refuses to delete the raw pictures without a person. About 1 GB stays in the ignored `raw/`; it goes with the worktree.
- **2026-12-23, photographs.** Searching Wikimedia Commons for whole trees gave fruit, seeds and streets, or nothing. Listing a species' category and choosing by file name worked. About 10 minutes.
- **2026-12-23, the Studio does not say when a tree is drawn.** Its note shows the leaf count although no picture has come, so my first run counted the crashing tamarisk as opened in 2 seconds. I had to watch the graphics queue myself. About 15 minutes. A "first picture drawn" mark in the page would have removed it.
- **2026-12-23, trees that crash.** Nothing between growing a family and publishing it checks that a browser can draw it. The 191 stills were all fine and four species still crash the Studio. The sweep of all 191 took 20 minutes; `studio-run.mjs` repeats it.
- **2026-12-23, publishing a batch.** `mcp-seed-library.mjs` cannot be started again without doubles and does not complete older families, so `publish.mjs` wraps it. About 30 minutes. A key the library refuses twice would have removed it.
- **2026-12-23, wrong address in the docs.** `docs/public-library-deploy.md` names telperion.pages.dev, which is a stranger's site. A token sent there would be lost.
