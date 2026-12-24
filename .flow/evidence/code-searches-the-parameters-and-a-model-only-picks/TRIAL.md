# Two species in one session: teak and hawthorn, 24 December 2026

One new session (Opus 5.6) did both, working by `docs/tuning-search.md` with the habit rules in the tool. Teak at 60 years, seeds 2, 102, 202; hawthorn at 200 years, seeds 5, 105, 205; both from the version before that day's hand repairs. The engine was this branch with `a-grown-tree-s-leaves-sit-the-way-its-species-says` merged in, because the hand repairs were made on an engine that had it: without it many leaf rows do nothing on a grown tree. Tokens come from the session's log.

| | Everything | Work after the start | Re-read | Model calls |
|---|---|---|---|---|
| Teak | 89,263 | 53,445 | 612,129 | 11 |
| Hawthorn | 29,655 | 29,655 | 642,697 | 7 |
| Both | 118,918 | 83,100 | 1,254,826 | 18 |
| **Per species** | **59,459** | **41,550** | 627,413 | 9 |

It took 4.3 minutes for both. **The bar of 50,000 new tokens per species is missed**, so ghost gum and witch hazel were not started (host's rule). At the same average, four species in one session would come to about 50,500 each: an estimate.

About 9,400 of the teak's tokens were one mistake: the page did not say that photograph paths are read relative to the brief, so `init` failed, and the session printed a family file. Both are in the page now.

## What moved

| Fault | Result |
|---|---|
| Teak: bark too pale | dark brown |
| Teak: leaves stand | from 15 degrees above level to 21 below |
| Teak: fork too high | first fork from 0.52 to 0.35 of the height; the conducting session found the habit no worse than the start on any seed |
| Teak: leaves too pale | not moved, the search missed it: 23 of 24 tries over three rows looked alike; leaf backs and transmission were not tried |
| Teak: long furrows, fluted foot | not tried |
| Hawthorn: bark too pale | dark grey-brown |
| Hawthorn: long bare low limbs | not moved: `basitony`, `crownClearFrac` and `branchReadiness` left them on every candidate, and no metric sees them |
| Hawthorn: flowers single, not in clusters | not tried, the budget was used up |

Nobody has judged whether either tree is closer to its photograph. The before, the hand-made and the searched version were drawn at one view and three seeds each for the owner; the pictures are not in the repository.

## What the tool still gets wrong

- A bark colour is three rows that move one by one, so four of six candidates came out green, pink or yellow, in both species. Moving the three together from light to dark is proposed, not built.
- A leaf colour hardly shows in the `whole` view, so nearly all its tries count as alike.

## A run before this one

The same two species were run once before the habit rules were in the tool: 105,935 new tokens for both, 52,968 each, 14 calls, 3 minutes. It is no trial of the finished tool.
