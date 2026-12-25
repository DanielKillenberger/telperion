# The tree check

Brings a species as close to the real plant as today's parameters allow, and lists what the engine cannot reach yet. It passes and refuses nothing. Code measures, lays out and keeps the list; two model sessions look at pictures and name differences; each severe one gets an ending. The maker of a tree is never one of its judges, and only the owner publishes.

| Part | File |
|---|---|
| The one measuring function | `crates/telperion-core/examples/species_metrics`, which `tune` and `species_measure` share |
| The one rubric | `rubric.md` |
| The judges' answers, and numbers against the sources | `answers.py`, `rules.py` |
| Every severe fault and its ending, the word for a species, the page of gaps | `faults.py` |
| Causes, and the engine's part | `sorting.md`, `gap.py`, `tries.py` |
| The guard against a repair that makes a tree worse | `closer.py`, `closer.md` |
| The same check for a tree in Studio, real or imaginary | `check_tree` and `file_engine_gap` of the MCP server (`docs/remote-mcp-deploy.md`), with one judge; its moves are untried and its gaps guesses until proven |
| Cases that hold the Python rules and the server's together | `cases.json` |

To screen the species still waiting, start with `docs/screen-a-species.md`. It also names what the judges miss.

## A run

A run is one folder, best under an ignored `raw/`, and a new one for each judging. Its `trees.json` lists the trees: `[{"item", "scientific", "common", "families": [one or three wire families], "seeds": [three]}]`.

1. **Facts.** `python3 -I scripts/tree-check/check.py facts <run>` lists the trees without a pack. A session builds each by `facts.md`: facts and four photographs, every quote checked word for word by `refs.py`, and every photograph with a size or age its source supports, or "size unknown". The pack's `stage` and `known_by` go into `pairs.json` as they are.
2. **Pictures.** Build once: `telperion-heavy 8 --threads 4 -- cargo build --profile ci --examples`, and for the cards `telperion-heavy 8 --threads 4 -- npm run build`. `draw.py <run>` measures and draws, and queues itself. `telperion-heavy 6 --share -- node scripts/tree-check/card.mjs <run>` draws the library card. Write `drawn/<item>/pairs.json`, ours beside the real plant at the same stage: for `whole`, `leaves` and `trunk` each `ours`, `ours_stage`, `real`, `stage`, `known_by` and, if wanted, `crop`. Paths start at the run folder.
3. **Both judges.** `check.py judge <run>` writes one prompt a batch for the first judge and for the second, a model of another family. Start one session for each with "Read the file and do what it says" and store its last message under the name printed. A tree without all its pictures is left out, by name.
4. **The list.** `check.py faults <run> [the species' earlier run]` writes `faults.json`: every `fatal` or `major` fault, what the numbers say, and after them the notes, which need nothing. With an earlier run its faults and endings come first.
5. **Endings.** Give each fault one by `sorting.md`: *mended*, *engine gap*, *defect* or *not a fault*. A fault without one is *open*.
6. **Result.** `check.py result <run>` checks that each ending has its proof and writes `RESULT.md`. A species is **at reach** when nothing is open: no move that was tried brings it closer, which does not mean that none exists. Otherwise it is **not finished**, and the open faults are named. It is **not judged** when a picture is missing or a judge did not open one.

`check.py gaps <page.md> <run> <run> ...` writes one page over all species: each gap once, its spec, and the species that show it, most species first. Write it again after a run; never edit it.

Never tell a judge how many faults are expected or what happens to them, and never change the questions to get a species through.

## One species, start to end, without a person

For the session that conducts: give it this section, the species' name and, where there is one, its family file. It starts the others, passes files between them and judges nothing itself.

| Role | Does | Measured with |
|---|---|---|
| Helper | facts, by `facts.md` | Haiku 5.5 |
| Maker | fits and repairs with `tune`, finds the photographs of `pairs.json` | Opus 5.6 |
| First judge, second judge | look at the pictures; new sessions every round, of two model families | Astra 6.3, Opus 5.6 |
| Sorter | gives each fault its ending by `sorting.md`; neither the maker nor a judge | Opus 5.6 |

1. **Fit.** `tune init <species> --brief FILE`, with the nearest preset as `base` and the age it is sold at. A species that already has a family file starts with `--family FILE` in place of a base, and the brief's `sourced` passes on the sources of its `/traits/wood` rows. Then patch until the sheet matches the facts and photographs, one group of rows at a time: stems and fork, trunk line, crown, height, bark, leaves, flowers.
2. **Check.** Put HEAD's `family.json` into `trees.json` with three seeds the maker has not used, then steps 1 to 4 of "A run". Facts are made once and kept.
3. **Sort.** The sorter takes every fault without an ending.
   - *Repairable*: the maker gets the fault and the rows named, nothing else of the judges' answers.
   - *Not known yet*: the maker makes the one try that settles it, and the sorter looks again.
   - *Engine gap*: `gap.py file`, or the name of the spec that has it. *Defect*: a bug report with its picture. *Not a fault*: the photograph that contradicts the judge.
4. **Repair.** The maker keeps or drops a change by the photograph and, where the target has a number, by that number. A repair that makes another fault worse at every value tried is a gap, with both tries as its proof (`against` in `sorting.md`).
5. **Guard.** After the round, `closer.py` lays the version before it and the version after it beside the photograph, three trees against three at the same seeds and cameras, and two judges say which is closer, without knowing which is which. Only when both find the older one closer does the change go back. One objection, or `equal`, is written down and sends nothing back. This guards against getting worse; it is no proof of getting better. Tested on trees spoiled on purpose: both objected to 5 of 5, and to 0 of 5 where only the seeds had changed (`.flow/evidence/qa-brings-a-species-as-close-as-its-parameters-reach/GUARD-TEST.md`).
6. **Again from 2**, with new seeds and new judges, three rounds at most (a proposal). Then the species is at reach, or not finished with its open faults named.

Each species ends in one line: at reach, or not finished (what is open), and its gaps. A gap does not hold a species back by itself; one without which the tree reads as another plant is marked for the owner. The owner sees before and after, three trees each, with the gaps in a line or two, and decides what is published.

For many species, steps 1 and 4 run one by one, and step 2 runs on one folder for all: a judge takes about ten trees at a time.

### What it costs

Measured on 23 Dec 2026 (`.flow/evidence/the-tree-check-knows-an-engine-gap-and-writes-its-spec/COST.md`). "New" tokens are read for the first time or written; "cached" ones are read again.

| Per species | Time | New tokens | Cached |
|---|---|---|---|
| Facts, once | 53 s | 26,000 | 0.8 M |
| Facts with photographs of known size, once (24 Dec, 3 species) | 4 min | 79,000 | 2.0 M |
| Measuring and drawing | 11 to 18 s, up to 106 s when the card is shared | none | none |
| First judge | 6 s | 9,000 | 0.06 M |
| Second judge | 7 s | 9,000, or 13,000 with photographs | 0.02 M |
| Both judges, only two species in a session (24 Dec) | 50 s | 48,000 | 0.2 M |
| Both judges of the guard, only two species in a session (24 Dec) | 35 s | 48,000 | 0.2 M |
| One repair, photographs of the same stage included | 17 min | 250,000 | 6.8 M |

A repair in which code searches the rows and a model only picks (`docs/tuning-search.md`), measured on 24 Dec 2026 with two species in one session: 2.1 minutes, 59,000 new tokens and 0.6 M cached per species, with the photographs already found. For 190 species that is about 7 hours and 11 M new tokens, an estimate from two. It mended bark colour, leaf hang and a fork, and left other faults; nobody has judged its trees yet, so the table below keeps the repair by hand.

| 190 species, estimated | Time | New tokens |
|---|---|---|
| Checked once, every tree seen by both judges | about 1.5 h | 9 M |
| and half of them repaired once and judged again | about 29 h | 35 M |
| and all of them repaired once and judged again | about 57 h | 60 M |

The table was made before the photographs. They add about 10 M new tokens, and about four hours however many helpers run, because we ask Commons once in five seconds. That is an estimate from three species.

The hours are for one maker at a time with the card free. Four makers side by side would take about a quarter of the repair time, which nobody has tried. Proving an engine gap adds about 5 minutes of growing and drawing for each gap, not for each species.

So judging is cheap, and repair is over nine tenths of the time. Close the gaps many species share, or let the owner park them, before those species are repaired.

### What still stands in the way

- The way back has never run: from an open fault to the maker, and with new trees to the judges again. Facts to result and the guard ran on hawthorn and witch hazel on 24 Dec 2026 (`.flow/evidence/qa-brings-a-species-as-close-as-its-parameters-reach/FIRST-RUN.md`); both came out "not finished", with the owner calling both good enough.
- The guard and the owner disagree on the one tree where both judges objected, the hawthorn. A joint objection to a tree the owner has approved is shown to the owner and changes nothing.
- The helper finds photographs of known size, but not yet of the right stage: in the trial they were record trees of 58 m and 400 years, where the list also held a plantation of 26 years. The brief now asks for the plant nearest the age sold, which nobody has tried. No trunk had a known size (`.flow/evidence/every-photograph-has-a-size-and-a-session-starts-from-a-family/TRIAL.md`).

## What it cannot say yet

- Whether a tree is good enough. On ten trees the owner had judged, the check refused five of the six good ones, though its main findings were real (`.flow/evidence/the-check-learns-from-the-owner/TEN.md`). So the findings stay and the grade is gone.
- The trunk thickness of a plant with several stems: the measuring function leaves out stems that began as side shoots at the ground. Such a trunk is marked "not proven" and is no fault. The fix is R8 of the open spec `a-grown-tree-s-leaves-sit-the-way-its-species-says`.

`python3 -m unittest discover -s scripts/tree-check` tests the rules, the endings, the layout of a run and the filing, without a model, a tree or the network.
