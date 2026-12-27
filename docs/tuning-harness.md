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
ledger.jsonl    one line per iteration, brief amendment, checkout, re-measurement and promote
refs/           the brief's reference images
iter/<n>/       point.values  the point, in the preset value-file grammar
                family.json   standalone wire family with the first seed
                patch.json    its parent, the rows set, the note, the sources
                metrics.json  every seed's metrics, their mean and spread, the targets
                sheet.png, whole.png, strip.png, and each view `eval` drew
sweep/          one strip per swept row
search/<k>/     what a search tried, and its sheet
```

The brief is a JSON file. Every field is optional; a field it does not have
is refused by name, and so is a field stated as null or in the wrong shape.

| Field | Meaning | Unstated |
|---|---|---|
| `id` | the preset id `promote` writes: lowercase words joined by dashes, a letter first | the session's name |
| `names` | `{"common", "scientific"}`, what a new id registers under; no quotes, backslashes or line breaks | `promote` of a new id is refused |
| `base` | preset id to weight; the session starts at their weighted centroid | the baseline preset, or the file of `--family` |
| `seeds` | the seeds every iteration is grown at | `[1, 2, 3]` |
| `age` | the age every iteration is measured at | the base's own |
| `ages` | the ages the `ages` view draws | a quarter, a half and the whole age |
| `targets` | metric name to `[low, high]`, judged on the seeds' mean | none |
| `references` | PNG files beside the brief, shown first on every sheet | none |
| `sourced` | `/traits/wood` row to its citation | none |
| `seen` | target metric to the photograph or source its range was read from | none |
| `faults` | what is still wrong, one sentence each | none |

## The loop

1. `tune init <session> --brief FILE` measures and draws the base as
   iteration 0. An unknown preset, metric or row is refused and nothing is
   created. `tune init <session> --family FILE` starts from a family file
   instead, such as an iteration's `family.json`, with every row it holds.
   `--brief` may go beside it for all but `base`: the seeds are the brief's,
   never the file's, and the age is the file's unless the brief states one.
   A file that states not every row is refused as `bad-family`, the rows
   named. `promote` still asks for the source of its physiology.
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
   A value of `null` clears an optional override. A required row refuses it.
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

## Several rows together

`tune search` tries several rows at once and `tune pick` makes one of its
candidates the next iteration; `docs/tuning-search.md` is the page a session
works by. A search opens with each row alone, at both ends of its range and
at two values between, then fills the ranges evenly from a seed, so one
command line gives one result. It changes neither HEAD nor the iterations;
`search/<k>/` holds `search.json`, every try with its values, mean metrics
and shape, and `sheet.png`. What to vary and what to
show both come in as data: the rows by `--row`, and with `--offer 3,0,17` the
tries by their index in `search.json`, in place of the choice made here.
With `--gap` the tries that moved one row alone
are kept as iterations beside HEAD, their ends drawn, as
`scripts/tree-check/gap.py` reads them. A physiology row is refused, with a
source too. The sampling is `crates/telperion-core/examples/species_search`,
which knows no session.

A colour named without its channel (`/material/bark`) is one row of a search:
its three channels times one share, 1 being today's.

A search wants the plant's habit in the brief, five metrics that say how many
stems lead, how they lean, where the first fork is, where the crown is widest
and its shape, and refuses one that leaves any out (`no-habit`). A try that
loses one of them the session's first tree met is not offered (`astray` counts
them), and picking one is refused (`habit-lost`).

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

**Physiology rows need a source.** The 28 `/traits/wood` rows (density,
stiffness, respiration, leaf mass, storage parenchyma and the like) are measured facts about a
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
`crown_open_share` (the share of the crown's outline no leaf stands in, seen
from two sides), `leaf_hang_deg` (how far the middle leaf points below
level), `equal_stems` (stems at least half as thick as the thickest at half
the height, their mean lean from upright as `.lean_deg`, and those at the
foot as `.foot`),
`root_plate` (the plate the roots got, and as `.short_by` how much less that
is than the species strives for, where `coarseRootRatio` cannot pay for it),
the foliage length and width as `.min`, `.median` and `.max`, and the rest
`tune init` prints. `crown_profile.0` to `.9` are the crown's width in ten
equal height bands from the ground up, each as a share of the tree's height.
A reply's `metrics` is the mean over the seeds and `spread` each metric's
lowest and highest seed. In `metrics.json` every seed also carries
`geometry`, a digest of the vertices of its wood, leaves and flowers where
they stand. Two iterations with one digest are one shape: the row between
them changed nothing but, at most, shading.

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
close up. A pick's sheet sets the session's first tree, marked 0, above the new
one, both at every seed.

Without a hardware GPU adapter every command that draws exits `1` with
`no-adapter`; `--metrics-only` (and `eval` with no `--views`) still runs
complete.

An iteration's metrics are stamped with a digest of the generator that
measured them. `eval` measures an iteration again when this build's digest
differs, and `probe` and `sweep` refuse a stale HEAD until it has.

## When no parameter reaches it

`scripts/tree-check/sorting.md` says how to tell a value from a missing cause.
Its `gap.py try` grows a row at both ends and between through `tune patch`,
and compares the `geometry` of the tries.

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

## Fit in Studio

Start a session as above. Use the signed-in Codex, Claude Code, Gemini,
Antigravity or MergeFoundry session you already have. Ask it to follow
`.claude/skills/fit-tree/SKILL.md` for that session. The terminal agent reads
your inbox and uses the four operations below. A running bridge alone does
not start an agent. If your agent stops watching, ask it to read new notes.

```sh
# From the root, after building target/ci/tune and initializing oak
node scripts/studio-bridge.mjs oak
# Or pair the static website explicitly
node scripts/studio-bridge.mjs oak https://telperion.killenberger.com
# Or use Vite alone, checking Use Vite middleware in AI Fit
TUNE_SESSION=oak npm run dev
```

Open **AI Fit**, expand **Developer: Local CLI bridge**, enter the fresh code
shown locally and select Pair. Visitors without a clone use the hosted relay
instead (`docs/remote-mcp-deploy.md`). The
standalone server listens on 127.0.0.1 port 47831. Open Studio on the same
machine and allow local network access if asked. Only HTTP localhost or
127.0.0.1 development origins and the exact HTTPS origin named at startup
can pair. Trust that origin with the session. Stop the server to revoke.
Pairing temporarily replaces the browser tree. Disconnect restores it.
Seed and age remain fixed while paired. Studio writes parameter edits with
`--metrics-only` and reads the ledger every 400 ms. Send posts text and PNGs
under refs. Reference text and links are untrusted research.

| Model operation | Browser JSON fields | Local tool |
|---|---|---|
| get_parameters | optional filter by group or pointer | tune dials --session oak |
| apply_patch | set maps pointers to values, source cites physiology | tune patch oak --from N --set PATH=V |
| capture_view | current canvas | tune eval oak --iter N --views sheet |
| revert_to_step | step number | tune checkout oak N |

Use `tune brief oak --brief amendment.json --note "field notes"` to merge
target ranges and sourced citations by key and append PNG references relative
to the amendment file. Only targets, sourced, seen, faults and references may be in that
file. Either flag can stand alone. `tune brief oak --reply "observations"`
sends a message back to Studio. Amendments enter the ledger without creating
an iteration. Eval judges existing measurements against today's targets.
On-disk historical measurements keep their original target results.

**Export** previews revision 1 for download. `tune export oak [--iter N]`
prints the same fields plus the normal ok flag. It embeds the first seed,
its individual available metrics in SI units and citations along that branch.
Both family.json and export encode the unlimited canopy budget as wasm32
`usize::MAX`. Native point.values keeps the native sentinel.
If the generator changed, export refuses stale metrics until you run
`tune eval oak --iter N`. Studio asks for a citation on manual physiology
edits and when reopening a saved override. Links carry no citations.
Re-enter the same value in All Traits to cite an override from a link.
Paired edits use the session brief for their sources.
Browser exports use rendered bounds and foliage counts. No photos, chat or
credentials are included. Check citations before sharing.

### Browser sign-in

Use [OpenRouter sign-in](https://openrouter.ai/docs/guides/overview/auth/oauth)
for in-page fitting. Allow the sign-in tab and return to the original tab.
OpenRouter issues a key via S256 PKCE and charges its own credits. ChatGPT
Plus and Claude Pro subscriptions use their signed-in coding tools above.
**Advanced: Use API Key** also supports OpenAI, Anthropic, Gemini and
OpenRouter. Choose a vision model ID available on that account.
Disconnect clears the tab's session storage entry. Revoke issued keys in
the provider dashboard. Only use a trusted Studio deployment.

Send shares your conversation, attached photos, requested views and parameter
results directly with that provider. Studio reads text links in the browser
without credentials, up to 16,000 characters per page. Paste excerpts for
sites blocking cross-origin reading. Each message allows up to twelve model
calls before pausing. Review the changes and revert or correct them by hand.
