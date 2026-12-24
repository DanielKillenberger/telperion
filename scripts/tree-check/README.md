# The tree check

Says whether a drawn tree is good enough to be published under a species' name, and when it is not, whether parameters can mend it or the engine must change. Code measures, lays out and decides; two model sessions look at pictures. The maker of a tree is never one of its judges.

| Part | File |
|---|---|
| The one measuring function | `crates/telperion-core/examples/species_metrics`, which `tune` and `species_measure` share |
| The one rubric | `rubric.md` |
| The rule over the answers | `verdict.py`; numbers against the sources: `rules.py` |
| Causes, and the engine's part | `sorting.md`, `gap.py`, `tries.py` |
| The same check for a tree in Studio, real or imaginary | `check_tree` and `file_engine_gap` of the MCP server (`docs/remote-mcp-deploy.md`), with one judge |
| Cases that hold the Python rules and the server's together | `cases.json` |

To screen the species still waiting, start with `docs/screen-a-species.md`. It also names what the judges miss.

## A run

A run is one folder, best under an ignored `raw/`. Its `trees.json` lists the trees: `[{"item", "scientific", "common", "families": [one or three wire families], "seeds": [three]}]`.

1. **Facts.** `python3 -I scripts/tree-check/check.py facts <run>` lists the trees without a pack. A session builds each by `facts.md`: facts and four photographs, every quote checked word for word by `refs.py`, and every photograph with a size or age its source supports, or "size unknown". The pack's `stage` and `known_by` go into `pairs.json` as they are.
2. **Pictures.** Build once: `telperion-heavy 8 --threads 4 -- cargo build --profile ci --examples`, and for the cards `telperion-heavy 8 --threads 4 -- npm run build`. `draw.py <run>` measures and draws, and queues itself. `telperion-heavy 6 --share -- node scripts/tree-check/card.mjs <run>` draws the library card. Write `drawn/<item>/pairs.json`, ours beside the real plant at the same stage: for `whole`, `leaves` and `trunk` each `ours`, `ours_stage`, `real`, `stage`, `known_by` and, if wanted, `crop`. Paths start at the run folder.
3. **First judge.** `check.py first <run>` writes one prompt a batch. Start one session for each with "Read the file and do what it says" and store its last message under the name printed.
4. **Second judge.** `check.py second <run>` does the same for the trees the first judge or the numbers refuse. Use a model of another family and do not tell it why it is asked.
5. **Result.** `check.py result <run>` writes `RESULT.md` and `result.json`: publish; fix, when both refuse; ask the owner, when they differ or doubt; fix the card, when only the card misleads; not judged, when a picture is missing or a judge did not open it.
6. **Causes.** Sort the severe faults by `sorting.md`. An engine change becomes a spec through `gap.py`.

Never tell a judge how many trees are expected to pass, and never lower the rubric to reach a number.

A number that is only in doubt does not stop a tree by itself: the judge reads the same measurements and sources in the sheet and settles it. On the 31 sound trees of the first trial, asking the owner about each such doubt would have sent 6 to them. A tree the measuring tool refuses does go to the owner.

## One species, start to end, without a person

For the session that conducts: give it this section, the species' name and, where there is one, its family file. It starts the others, passes files between them and judges nothing itself.

| Role | Does | Measured with |
|---|---|---|
| Helper | facts, by `facts.md` | Haiku 5.5 |
| Maker | fits and repairs with `tune`, finds the photographs of `pairs.json` | Opus 5.6 |
| First judge, second judge | look at the pictures; new sessions every round, of two model families | Astra 6.3, Opus 5.6 |
| Sorter | names causes by `sorting.md`; neither the maker nor a judge | Opus 5.6 |

1. **Fit.** `tune init <species> --brief FILE`, with the nearest preset as `base` and the age it is sold at. A species that already has a family file starts with `--family FILE` in place of a base, and the brief's `sourced` passes on the sources of its `/traits/wood` rows. Then patch until the sheet matches the facts and photographs, one group of rows at a time: stems and fork, trunk line, crown, height, bark, leaves, flowers.
2. **Check.** Put HEAD's `family.json` into `trees.json` with three seeds the maker has not used, then steps 1 to 5 of "A run". Facts are made once and kept.
3. **Act on the outcome.**
   - *publish*: done.
   - *fix the card*: draw another card and judge again. The tree stays as it is.
   - *not judged*: supply what `check.py` names, once. Still not judged: ask the owner.
   - *ask the owner*: put the pictures and both answers on the owner's list and go on with the next species.
   - *fix*: the sorter takes every severe fault.
4. **Repair, or stop at the engine.**
   - *Repairable*: the maker gets the faults and the rows named, nothing else of the judges' answers. Back to 2 with new seeds and new judges.
   - *Not known yet*: the maker makes the one try that settles it, and the sorter looks again.
   - *Engine change*: `gap.py file`. The species waits for that spec. Repair its other faults meanwhile.
   - *Defect*: a bug report with its picture. The species waits for the fix.
5. **Stop after three repairs** (a proposal). A fault that outlives its repair goes back to the sorter as a possible engine gap. After the third refusal the species goes on the owner's list with what was tried. Never change the rubric, the seeds or a judge to get a species through.

Each species ends in one line: done, waits for an engine change (which spec), waits for a defect (which report), or ask the owner (why). The loop publishes nothing. Publishing the species that are done is one step for the whole list, after the owner's yes.

For many species, steps 1 and 4 run one by one, and step 2 runs on one folder for all: a judge takes about ten trees at a time.

### What it costs

Measured on 23 Dec 2026 (`.flow/evidence/the-tree-check-knows-an-engine-gap-and-writes-its-spec/COST.md`). "New" tokens are read for the first time or written; "cached" ones are read again.

| Per species | Time | New tokens | Cached |
|---|---|---|---|
| Facts, once | 53 s | 26,000 | 0.8 M |
| Facts with photographs of known size, once (24 Dec, 3 species) | 4 min | 79,000 | 2.0 M |
| Measuring and drawing | 11 to 18 s, up to 106 s when the card is shared | none | none |
| First judge | 6 s | 9,000 | 0.06 M |
| Second judge, if asked | 7 s | 9,000, or 13,000 with photographs | 0.02 M |
| One repair, photographs of the same stage included | 17 min | 250,000 | 6.8 M |

A repair in which code searches the rows and a model only picks (`docs/tuning-search.md`), measured on 24 Dec 2026 with two species in one session: 2.1 minutes, 59,000 new tokens and 0.6 M cached per species, with the photographs already found. For 190 species that is about 7 hours and 11 M new tokens, an estimate from two. It mended bark colour, leaf hang and a fork, and left other faults; nobody has judged its trees yet, so the table below keeps the repair by hand.

| 190 species, estimated | Time | New tokens |
|---|---|---|
| Checked once, every tree seen by both judges | about 1.5 h | 9 M |
| and half of them repaired once and checked again | about 29 h | 35 M |
| and all of them repaired once and checked again | about 57 h | 60 M |

The table was made before the photographs. They add about 10 M new tokens, and about four hours however many helpers run, because we ask Commons once in five seconds. That is an estimate from three species.

The hours are for one maker at a time with the card free. Four makers side by side would take about a quarter of the repair time, which nobody has tried. Proving an engine gap adds about 5 minutes of growing and drawing for each gap, not for each species.

So checking is cheap, and repair is over nine tenths of the time. How many species need it is not known before the owner has judged the pilot species.

### What still stands in the way

- The loop has never run from start to end. Each step has run on its own, the judges on an earlier form of the prompt.
- The helper finds photographs of known size, but not yet of the right stage: in the trial they were record trees of 58 m and 400 years, where the list also held a plantation of 26 years. The brief now asks for the plant nearest the age sold, which nobody has tried. No trunk had a known size (`.flow/evidence/every-photograph-has-a-size-and-a-session-starts-from-a-family/TRIAL.md`).

## What it cannot say yet

- How many minor faults refuse a tree is a proposal until the owner has judged the pilot species.
- The trunk thickness of a plant with several stems: the measuring function leaves out stems that began as side shoots at the ground. Such a trunk is marked "not proven" and refuses nothing. The fix is R8 of the open spec `a-grown-tree-s-leaves-sit-the-way-its-species-says`.

`python3 -m unittest discover -s scripts/tree-check` tests the rules, the layout of a run and the filing, without a model, a tree or the network.
