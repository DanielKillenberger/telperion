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

## A run

A run is one folder, best under an ignored `raw/`. Its `trees.json` lists the trees: `[{"item", "scientific", "common", "families": [one or three wire families], "seeds": [three]}]`.

1. **Facts.** `python3 -I scripts/tree-check/check.py facts <run>` lists the trees without a pack. A session builds each by `facts.md`: photographs and facts, every quote checked word for word by `refs.py`.
2. **Pictures.** Build once: `telperion-heavy 8 --threads 4 -- cargo build --profile ci --examples`. `draw.py <run>` measures and draws, and queues itself. `telperion-heavy 6 --card -- node scripts/tree-check/card.mjs <run>` draws the library card. Write `drawn/<item>/pairs.json`, ours beside the real plant at the same stage: for `whole`, `leaves` and `trunk` each `ours`, `ours_stage`, `real`, `stage`, `known_by` and, if wanted, `crop`. Paths start at the run folder.
3. **First judge.** `check.py first <run>` writes one prompt a batch. Start one session for each with "Read the file and do what it says" and store its last message under the name printed.
4. **Second judge.** `check.py second <run>` does the same for the trees the first judge or the numbers refuse. Use a model of another family and do not tell it why it is asked.
5. **Result.** `check.py result <run>` writes `RESULT.md` and `result.json`: publish; fix, when both refuse; ask the owner, when they differ or doubt; fix the card, when only the card misleads; not judged, when a picture is missing or a judge did not open it.
6. **Causes.** Sort the severe faults by `sorting.md`. An engine change becomes a spec through `gap.py`.

Never tell a judge how many trees are expected to pass, and never lower the rubric to reach a number.

A number that is only in doubt does not stop a tree by itself: the judge reads the same measurements and sources in the sheet and settles it. On the 31 sound trees of the first trial, asking the owner about each such doubt would have sent 6 to them. A tree the measuring tool refuses does go to the owner.

## What it cannot say yet

- How many minor faults refuse a tree is a proposal until the owner has judged the pilot species.
- The trunk thickness of a plant with several stems: the measuring function leaves out stems that began as side shoots at the ground. Such a trunk is marked "not proven" and refuses nothing. The fix is R8 of the open spec `a-grown-tree-s-leaves-sit-the-way-its-species-says`.

`python3 -m unittest discover -s scripts/tree-check` tests the rules, the layout of a run and the filing, without a model, a tree or the network.
