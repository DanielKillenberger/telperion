# One species, from target sheet to "at reach"

For the maker of one species. Every tree is built new: from its facts and photographs, with the engine as it is on the day the generator is declared frozen. The recipes of December are not opened. The rules are those of `scripts/tree-check/README.md`; this page only puts them in the order one maker works in, and adds the target sheets. Nobody has yet run it from start to end: the first batch does, and its times and tokens replace the estimates below.

Who does what:

| Role | Does | Never |
|---|---|---|
| Maker, Opus 5.6 | steps 1 to 6, 9 and 10, for one species | sees the judges' answers as a whole; judges its own tree |
| First judge Astra 6.3, second judge Opus 5.6 | step 7, new sessions every round | hear how many faults are expected, or what the owner said |
| Sorter, Opus 5.6 | step 8 | is the maker or a judge |
| Host | starts the others, passes files, gives out the graphics card | judges |

## Once, before the first species (host)

1. Write down the commit at which the generator is frozen. Every builder works at that commit.
2. In each builder's own checkout: `npm ci`, `npm run build`, `cargo build --profile ci -p telperion-tune`, `cargo build --profile ci --examples`. Two checkouts never share a `target/` folder.
3. Grow each of the ten pilot species once at that commit and keep its complete family file (`family.json`) in one folder. A built-in starting point is named in a brief by its id; an accepted pilot is not built in, so `tune init` needs its file. The approved rows are on branch `species/pilot-ten-approved`. A file that states not every row is refused as `bad-family`, with the rows named.
4. Run the first batch (`BATCHES.md`) before any other, and set the number of species per builder from what it measured.

## One species (maker)

One heavy job at a time, at most 8 threads. `<n>` is the species' number, `<slug>` its folder of target sheets. Write down the time and the tokens at the start and after steps 5, 7 and 9.

**1. Read the target.** `target.json`, then every photograph, once. In your own words write down what makes this plant recognisable, and what the sheet calls unknown. Read its line in `BATCHES.md`: the starting point, the causes that differ, and what the engine cannot do yet. An unknown line stays unknown: it gets no target, and it is not filled from memory. The list `disagree` under `numbers` names lengths that describe another plant than the photographs do, mostly a forest height beside a garden crown: do not fit both, take the share for the shape and the height for the size.

**2. Lay out the run.** Make `.tune/species-<n>/run-1/packs/<n>/` and copy the species' folder there. `python3 -I scripts/tree-check/refs.py check <that folder>` must find every quote.

**3. Write the brief** (`docs/tuning-search.md`, part 1).
- `base` is the starting point named in `BATCHES.md`; `age` is the age the sheet asks for; `seeds` are 1, 2, 3.
- A target is a range the sheet supports. Where the sheet has a height at the age, that is the target; where it has only a mature height, say so in `seen` and take it only if the plant is mature at that age. A photograph gives shares and angles even when its size is unknown: `crown_width_height_ratio`, `crown_widest_share`, `equal_stems`, `equal_stems.lean_deg`, `equal_stems.from`. Those five are the habit, and `search` refuses a brief without them.
- `crown_base_m` comes from the line for the open, or from the line for a stand if the tree is to be drawn as a forest tree. Never from both. The measured street trees are often pruned from below.
- `references` are the photographs as PNG.
- `/traits/wood` rows move only with a cited source, named under `sourced`.

**4. Start.** `target/ci/tune init species-<n> --brief FILE` for a built-in start, with `--family FILE` as well for a pilot. Look at the sheet: ours at three seeds beside the photographs.

**5. Fit, one group of rows at a time.** Later groups do not undo earlier ones, except that whatever costs carbon moves the height.

   1. stems and fork
   2. line of the trunk and of the limbs
   3. crown: angle of the limbs, spread, how strong the leader is, how closely neighbours stood
   4. height, corrected now, before the leaves
   5. bark and foot of the trunk
   6. twigs and leaves: the outline of one leaf first, then number and hang
   7. flowers and fruit: the place first, then the form

   Name the cause before you move a row: what does this plant do as it grows that the starting point does not? Use `tune patch` when the outline is wrong; it needs a view of the whole tree. Use `tune search` for one named fault that a number or a close picture shows, with a time limit of 10 minutes. After each group look at all three seeds beside the photograph. Three trees that look like copies, or a tree that is too regular and clean, are a fault. Go to the next group when the photograph no longer tells you what to change in this one.

**6. Hand over for judging.** Write HEAD's `family.json` and three seeds you have not used into the run's `trees.json`. Then `draw.py <run>` and `card.mjs <run>`, on the card when the host gives it. Write `pairs.json`: ours beside the real plant, same part, same stage; most photographs say "size unknown". Open every `whole.jpg` and `close.jpg` yourself: an empty or cut picture is drawn again, not judged. Write down beside them the four things the judges miss: a crown shaped by wind, a trunk darker near the ground, the length of the bare trunk, too many leaves or twigs.

**7. Judges.** The host runs `check.py judge <run>`, starts one new session of each judge, stores their last messages under the names printed, then runs `check.py faults <run> [the round before]`. About ten species can share one run folder, which makes the judges cheap.

**8. Endings.** The sorter gives every fatal or major fault one ending by `scripts/tree-check/sorting.md`:

   | Ending | Then |
   |---|---|
   | not a fault | the photograph that contradicts the judge is named |
   | engine gap | the spec that has it is named, or `gap.py try`, `check`, `file` prove a new one. Only after every related row was swept |
   | defect | a bug report with its picture |
   | open, repairable | the maker gets the fault and the rows, nothing else |
   | open, not known | the maker makes the one try that settles it |

**9. Repair and guard.** The maker repairs what is repairable. Then `closer.py draw`, `lay` and `read` lay the version before the round and the one after it beside the photograph, without saying which is which. A change goes back only when both judges find the older one closer.

**10. Again from step 6** in a new run folder, with new seeds and new judges, at most three rounds.

`check.py result <run>` ends the species: **at reach** when no fault is open, otherwise **not finished** with the open faults named. At reach says that no move that was tried brings the tree closer. It is not a claim that the tree is good. A gap does not hold a species back by itself; one without which the plant reads as another species is marked for the owner. Only the owner decides what is published.

## What the maker hands back

- the family file and the seeds of the last round, and the session's folder
- `RESULT.md` of the last round, and one line: at reach, or not finished and what is open
- the gaps by spec name, and new ones with their proof
- before and after, three trees each, beside the photographs
- time and tokens for fitting, for the pictures and judges, and for repair
- anything the target sheet got wrong, corrected there with its source
- friction, written down when it happened

## Stop and ask

Stop and ask the host, rather than work around it: when a repair would need a change of the engine; when the starting point refuses to grow; when the sheet contradicts its own photographs; when a pass costs more than twice what the first batch measured.

## What it should cost

Estimates, all from the measurements in `scripts/tree-check/README.md`; the first batch replaces them.

| Step | Time for one species | Basis |
|---|---|---|
| Facts and photographs | none | the target sheets have them |
| Fit from a starting point | unknown | the pilots took 4 to 7 minutes of drawing for a refit, sources and photographs not counted. A new tree from another species was never timed |
| Drawing for the judges | 11 to 18 s, up to 106 s when the card is shared | measured |
| Both judges | about 15 s in a run of ten | measured |
| One repair | 2 minutes by search, 17 by hand | two species; one |
