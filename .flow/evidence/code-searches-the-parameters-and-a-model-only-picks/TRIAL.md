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

## Were the ranges too timid?

No. Read afterwards from the records of the trial's searches, no new run. Only the offered tries were drawn and kept, so for the form this counts numbers, not looks: how much the crown's width in ten height bands differs from the start, summed, and its height, width and shape, as means of three seeds.

| Form search | Tries | A tenth or more off the start | Outline a quarter or more off | Dropped for losing a habit target | Offered, outline off by |
|---|---|---|---|---|---|
| Teak 0 | 200 | 177 | 121 | 122 | 11 to 43 % |
| Teak 1 | 200 | 177 | 118 | 70 | 8 to 30 % |
| Hawthorn 0 | 200 | 185 | 136 | 144 | 6 to 38 % |
| Hawthorn 2 | 24 | 20 | 12 | 9 | 7 to 27 % |
| Together | 624 | 559 (90 %) | 387 (62 %) | 345 (55 %) | |

A try that moves several rows does not say which one did it, so the five largest differences are taken from the tries that move one row alone:

| Outline off by | Row | Value | Species |
|---|---|---|---|
| 96 % | `branchReadiness` | 0 | hawthorn |
| 88 % | `branchReadiness` | 0 | teak |
| 63 % | `branchReadiness` | 10.5 | hawthorn |
| 61 % | `branchReadiness` | 7.9 | hawthorn |
| 56 % | `crownClearFrac` | 0.8 | hawthorn |

`sympodialAbort` comes next, 38 % on the teak. The largest of all, 162 % on the hawthorn, moved all eight rows.

So the tries go far and the choice brings them back: the habit targets drop over half, the nearest to the targets come first, and the start already stood inside most of its wide targets. The teak's picked tree is 8 % off the start in outline. No search of the trial moved more than eight rows, where the hand-made versions differ from the same starts in 45 rows (teak) and 18 (hawthorn).

The colour searches were counted by the pictures the tool compares: of 24 leaf tries 23 looked like the start. Of the two bark searches' 48 tries it compared only the 12 it offered, and all 12 looked different.

## What the tool still gets wrong

- A bark colour was three rows that move one by one, so four of six candidates came out green, pink or yellow, in both species. Since the trial a colour moves from dark to light as one row; no trial has used that yet.
- A leaf colour hardly shows in the `whole` view, so nearly all its tries count as alike.

## A run before this one

The same two species were run once before the habit rules were in the tool: 105,935 new tokens for both, 52,968 each, 14 calls, 3 minutes. It is no trial of the finished tool.
