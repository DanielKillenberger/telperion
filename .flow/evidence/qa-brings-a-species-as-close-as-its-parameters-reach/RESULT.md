# Result, 24 December 2026

| Part | Where |
|---|---|
| R1 to R6, R9: endings, the guard, the list of gaps, the texts | pull request 373; the tests in [COMPARISON-TEST.md](COMPARISON-TEST.md) (failed) and [GUARD-TEST.md](GUARD-TEST.md) (passed) |
| R7: the first run on hawthorn and witch hazel, the owner's words, time and tokens | [FIRST-RUN.md](FIRST-RUN.md) |
| R7: the six species approved before | [SIX.md](SIX.md), and every gap in [GAPS.md](GAPS.md) |
| R7: teak, ghost gum and Norway spruce | not run; `teak-spruce-and-ghost-gum-go-through-the-qa-run` |
| R8: `check_tree` answers with moves and gaps | below |

## R8: what was tried

**Through a live Studio tab and the Worker**, on the RTX 3080, with stand-ins for GitHub and the model (`workers/mcp/stand-ins.mjs`). A Yoshino cherry of 12 years was checked once as a real tree and once as an imaginary one. Both came back `judged`, with the stand-in's fault, a move on `/traits/form/wanderRadPerM` from the tree's own 0.25 to 1.5, and no verdict. The Worker made two requests for each: the judge's with two pictures and no parameter, the sorter's with no picture and the parameter table. Step, seed, view, camera, address and history of Studio were as before. The page logged one 404 for `/api/trees/…`, since the local Studio has no library behind it. The MergeFoundry browser has no WebGPU adapter, so Playwright's headless shell ran it.

**The sorter's question with a real model.** Opus 5.5, the judge named in `wrangler.mcp.toml`, answered the exact text the Worker would send for the 9 faults of the hawthorn and the witch hazel, in a session of its own and not over the API.

- All 29 moves of the second answer passed the server's checks: the rows exist, the values are inside the bounds and not today's.
- They agree in good part with what the pictures of FIRST-RUN.md had shown, which the model did not know: `boughUpturn` towards 0 and `crownClearFrac` up for the hawthorn's crown; `basitony`, `basalStoolSpread` and `basalDecumbency` up for the witch hazel's stems; `/canopy/upward` down for its leaves.
- In the first answer it matched no gap that had been reported already, though two of the three offered fit. The question now asks it to go through the open gaps for every fault, also where it names moves. The second answer matched the hawthorn's flowers to theirs. It did not match the witch hazel's bare April crown, because the tree's sheet said October; it said so in its reason.
- One such request is about 24,000 new tokens and 2,400 out.

Not tried: the real model over the API, and with it the judge's own request without a verdict. That needs `JUDGE_KEY`, which the owner has to make. No move of the sorter was grown to see whether it helps.
