# Protocol: does a small decision model make the search cheaper and better?

Written on 24 December 2026, before the measured run. One measured run, whatever comes out. A bar missed ends the idea; nothing is repaired and tried again.

## The run

One fresh session of the large model (Opus 5.6) does both species, teak first, working only by `PAGE.md`. It reads the trial's brief, starts `drive.py` once per species, looks at one last sheet per species and picks or refuses. The small model is Gemini Decision 2 (`ask.py`).

| | Teak | Hawthorn |
|---|---|---|
| Age, seeds | 60 years; 2, 102, 202 | 200 years; 5, 105, 205 |
| Start | the rows of `79caab7a0` | the rows of `79caab7a0` |
| Hand-made version | the rows of `c02b783fc`, 24 December, 13:41 | the rows of `3eedd480b`, accepted by the owner |
| Brief, photographs | the trial's, unchanged | the trial's, unchanged |

- Rows are those in `changes.json` of the named commit, laid over the species' base; what a base leaves out is filled from the engine's baseline. `79caab7a0` differs from `c02b783fc` in 45 rows on the teak and from `16ea4bcea` in 18 on the hawthorn, the numbers `TRIAL.md` states for the trial's own start.
- A later teak, `a31f33900` of 15:07, came while the trial was running. Its distance is reported beside the other and decides nothing. The owner has called the hand-made teak "Not yet": it is a yardstick, not a good tree.
- Engine: this branch with `a-grown-tree-s-leaves-sit-the-way-its-species-says` merged in, as in the trial.
- Driver: four rounds of two steps, as `drive.py` stands in the commit that holds this file. It was tuned on the ghost gum and the rubber tree only. On those its picks took the gum from 1.09 to 0.60 and the rubber tree from 0.69 to 0.65, by the distance below; the last change, a clearer margin for a new form, was not run again on the gum.
- Rows under `/traits/wood` do not move.
- The small model compares with one photograph per species. Tuning cost $1.18 of the $2, a run with one photograph about $0.28, and a second photograph would add about half to that. (Added 24 December, 19:20, before the run.)

### Fixed on 25 December, 01:00, when the trial's own files had arrived and before the run

- The trial's starts equal the ones above in every row, and its hand-made teak equals `c02b783fc`.
- Its briefs are used unchanged. The photograph for the small model is `teak-old.png` (place 2) and `hawthorn-whole.png` (place 0), the ones that show the whole tree.
- The trial's own results, measured by the distance below: teak 0.495, where its start has 0.479; hawthorn 0.864, the same as its start, because the trial moved only its bark colour there. So a refused teak would still pass the second bar, which the report has to say, and a refused hawthorn would not.
- The hawthorn's photograph shows a wind-bent tree without flowers. The hand-made hawthorn was fitted to other photographs: a broad low tree in full flower. A run that follows its photograph need not come closer to it.
- The trial's session was a subagent of its builder and wrote its brief itself. This one is a child session, because a subagent's cache lasts five minutes here: each long wait for the driver would be counted as new tokens again.

## Bar 1: cost

Under 50,000 new tokens of the large model per species. New tokens are input, cache writes and output of every model call in the session's log, each call once, from the session's start to its last word, divided by two. Tokens read again from the cache stand beside it. The small model's calls and dollars are counted by `ask.py` and stand beside it too.

The session starts as a child session on this machine. Its start may differ in size from the trial's, which was 35,700 tokens on another machine; the bar holds with the start as it is, and the difference is reported.

## Bar 2: result

On both species, the picked tree is closer to the hand-made version than the trial's own result is. If the session refuses the driver's tree and keeps the start, the start is what is measured.

`distance.py` measures it, on the mean of the three seeds, with one engine for all trees:

- the metrics `docs/tuning-search.md` lists. Sizes and amounts count in doublings, shares of the height over 0.25, angles over 30 degrees, none more than 2; then their mean;
- the outline, the crown's width in ten height bands as a share of the height, each difference over 0.25, none more than 2; then their mean;
- the distance is the mean of these two.

Closer means a smaller distance by any amount. Both parts are reported, and each seed's own distance, so that a win inside the spread of the seeds is seen as one.

Beside the numbers stands a sheet per species: photograph, start, the trial's result, this result, hand-made, same seed and view. If the numbers and the picture disagree, `RESULT.md` says so.

## What the small model added

- Rows it named that the trial had not moved.
- Candidates it threw out, and how often that was wrong: thrown out although its distance to the hand-made version was smaller than that of the tree it was compared with. The same for those it kept.

## Limits

At most 2 dollars for the small model with the tuning before it. Google gets pictures of our trees, the reference photographs and plain questions about trees.
