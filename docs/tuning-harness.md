# The tuning harness

`tune` moves a species by hand: it checks a row change before anything
grows, grows the tree at every seed of the session, measures it, draws it and
keeps the step, so a caller can go back. It decides nothing. The caller, the
host session of a species run or the owner at a terminal, reads the reply,
looks at the sheet and chooses the next step. The code is
`crates/telperion-tune`; it calls no model, no network and no other program.

```sh
cargo build --profile ci -p telperion-tune     # target/ci/tune
tune schema                                    # the brief, a refusal, the ledger, the metrics
```

Every command prints one JSON object on stdout and exits `0` (done), `1`
(refused) or `2` (the command line was not understood). Progress goes to
stderr. A refusal is `{"ok":false,"error":{"code","path","message","admits"}}`:
`path` is the row, field or file refused and `admits` what would have been
taken in its place, each null where it does not apply. `--root DIR` names
the repository root where it is not the checkout the binary was built from.

## A session

A session lives in `.tune/<session>/` under the root, ignored by git:

```
brief.json      what the session starts from and is measured against
HEAD            the iteration the next patch steps from
ledger.jsonl    one line per iteration, checkout, re-measurement and promote
refs/           the brief's reference images
iter/<n>/       point.values  the point, in the preset value-file grammar
                patch.json    its parent, the rows set, the note, the sources
                metrics.json  every seed's metrics, their mean and spread, the targets
                sheet.png, whole.png, strip.png, and each view `eval` drew
sweep/          one strip per swept row
```

The brief is a JSON file. Every field is optional; a field it does not have
is refused by name, and so is a field stated as null or in the wrong shape.

| Field | Meaning | Unstated |
|---|---|---|
| `id` | the preset id `promote` writes: lowercase words joined by dashes, a letter first | the session's name |
| `names` | `{"common", "scientific"}`, what a new id registers under; no quotes, backslashes or line breaks | `promote` of a new id is refused |
| `base` | preset id to weight; the session starts at their weighted centroid | the baseline preset |
| `seeds` | the seeds every iteration is grown at | `[1, 2, 3]` |
| `age` | the age every iteration is measured at | the base's own |
| `ages` | the ages the `ages` view draws | a quarter, a half and the whole age |
| `targets` | metric name to `[low, high]`, judged on the seeds' mean | none |
| `references` | PNG files beside the brief, shown first on every sheet | none |
| `sourced` | `/traits/wood` row to its citation | none |

## The loop

1. `tune init <session> --brief FILE` measures and draws the base as
   iteration 0. An unknown preset, metric or row is refused and nothing is
   created.
2. `tune dials [--group G] [--session S]` lists every row a stage reads: its
   kind, unit, bounds, meaning, when it is dormant, its value at the
   session's HEAD (the baseline preset's without a session) and its span
   across the shipped presets.
3. `tune probe <session> [--rows GLOB]` steps each live row once each way at
   the first seed and makes no iteration. Each step reports how many metrics
   moved, the three that moved most and every target metric as `[before,
   after]`. `dormant` lists the rows whose steps moved no metric here,
   `drawn` the rows only the draw stage reads (no metric can answer for
   them; look at a picture), `unset` the options that hold no value, and
   `guarded` the physiology rows the brief gives no source, which are not
   stepped.
4. `tune sweep <session> --row PATH --steps K [--range LOW:HIGH]` measures K
   values of one row at every seed and draws them as one strip, without
   making an iteration. The range defaults to the row's span across the
   shipped presets, then its bounds. A value the generator refuses is told
   beside the others and left out of the strip. A physiology row is swept
   under `--source`, as it is patched.
5. `tune patch <session> --set PATH=V [--set ...] [--note T]` makes the next
   iteration from HEAD (`--from N` from another): the metrics at every seed
   and their mean, the crown profile, each target's status and distance, and
   the contact sheet. `moved` lists every metric whose mean changed.
   `--metrics-only` skips the pictures.
6. `tune log <session>`, `tune checkout <session> N` and `tune diff <session> A B` go
   back through the session: the ledger, HEAD moved to an earlier iteration,
   and the rows and metrics that separate two iterations with both drawn
   under one camera.
7. `tune eval <session> [--iter N] --views whole,bare,leaf,clay,bark,crown,strip,ages,sheet`
   draws the named views of an iteration into its folder. An iteration
   the generator refused answers `build-refused` again.
8. `tune look <session>` writes HEAD to `apps/studio/looks/<session>.json`
   and prints the Studio URL that opens it (`npm run dev` serves it).
9. `tune promote <session> [--dry-run]` writes HEAD into core (below).

`tune check --set PATH=V [--session S] [--source S]` runs a patch's checks
alone and grows nothing.

## What a patch refuses

All of these are refused before a tree grows, and no iteration is made:

| Code | Refused |
|---|---|
| `unknown-row` | a path the catalogue has not; `admits` lists the rows beside it |
| `retired-row` | a retired row; the message says what replaced it |
| `wrong-kind` | a value that is not the row's kind |
| `out-of-bounds` | a value off the row's bounds; `admits` states them |
| `relation` | a point `Family::validate` refuses, such as a range that runs backwards |
| `dead-row` | a row no stage reads: setting it changes no tree |
| `brief-row` | `/age` or `/skeleton/seed`, which the brief states |
| `unsourced` | a `/traits/wood` row with no source |

A build the generator itself refuses is different: it is what happened, so
it is recorded as an iteration with `status: "refused"`, the command exits
`1` with `build-refused` and the iteration's number, and HEAD stays where it
was. A refused iteration cannot be checked out or stepped from. Two
patches run at once take two numbers; HEAD is the one that finished last.

**Physiology rows need a source.** The 26 `/traits/wood` rows (density,
stiffness, respiration, leaf mass and the like) are measured facts about a
species, never fitted by eye. A patch moves one only with `--source
"<citation>"` or when the brief's `sourced` lists it; the citation is kept
in the iteration's `patch.json`. The same holds wherever a tree is grown at
another value of such a row: `sweep` wants the source, and `probe` steps
only the rows the brief lists. `promote` refuses, as `unsourced` and with
the rows named, a HEAD whose physiology differs from the preset's file in a
row that no patch on the way to HEAD cited and the brief does not list. That
is the case when a session for one species started from another's base; a
patch that sets each such row under `--source` cites it. Form, canopy, leaf,
material and surface rows need none.

## Metrics, targets and the sheet

The metrics are the core's own (`crates/telperion-core/examples/species_metrics`),
taken of the tree at each seed at the brief's age: `height_m`,
`crown_width_m`, `dbh_m`, `crown_base_m`, `leaf_area_m2`, `branch_count`,
the foliage length and width as `.min`, `.median` and `.max`, and the rest
`tune init` prints. `crown_profile.0` to `.9` are the crown's width in ten
equal height bands from the ground up, each as a share of the tree's height.
A reply's `metrics` is the mean over the seeds and `spread` each metric's
lowest and highest seed.

A target is inside its range, `below` or `above`. Its distance is zero
inside and otherwise the gap to the nearer end in widths of the range (for
a range that is one point, in that point's magnitude, and the plain gap
where the point is zero). The
session's `distance` is the largest of them and `met` says whether every
target is inside.

The contact sheet is one PNG, at most 1,568 px on its long edge: the
references, the current tree and its parent in the top row, the current tree
at every seed below, every tree under one camera so a size that moved reads
as moved. The reply's `tiles` gives each tile's label and rectangle. `bark`
is the trunk at breast height from two metres and `crown` the upper crown
close up.

Without a hardware GPU adapter every command that draws exits `1` with
`no-adapter`; `--metrics-only` (and `eval` with no `--views`) still runs
complete.

An iteration's metrics are stamped with a digest of the generator that
measured them. `eval` measures an iteration again when this build's digest
differs, and `probe` and `sweep` refuse a stale HEAD until it has.

## Promote

`tune promote <session>` writes HEAD to
`crates/telperion-core/presets/<id>.values` through core's own writer, over
the file as it stands: a row that moved takes its new value, every other
line and every comment stays, and the brief's age becomes the preset's. It
reads the file back and refuses one that is not HEAD. `--dry-run` reports
the same and writes nothing. `sources` gives the citation of each physiology
row the file gains.

A new id is registered in `crates/telperion-core/src/presets.rs` as a table
in work (`IN_WORK`): reachable through `Preset`, never listed or served. Its
reply's `format` names the command to run next, `cargo fmt -p
telperion-core`, because rustfmt lays the registry's new lines out its own
way.

The reply's `pins` lists what the change is expected to move: the family
digest in `crates/telperion-core/tests/catalogue_identity.rs`, the species'
`crates/telperion-core/tests/pins/<id>.json` where it has one, and every test that names the
preset. Promote records no verdict. Accepting a tree is the owner's, and
shipping a preset in work is `CATALOGUE`'s edit, made by hand.

## Timings

Measured on the RTX 3080 (Ryzen 9 5950X), `ci` profile, three seeds, by
`.flow/evidence/species-tuning-harness/timings.py`: a metrics-only patch
takes 0.01 to 0.07 s and a default patch with its sheet 0.48 to 0.63 s for
trees that build in 2 to 36 ms. A probe of the 322 rows open without a
source takes about 2 s at age 40; `--rows` narrows it.
