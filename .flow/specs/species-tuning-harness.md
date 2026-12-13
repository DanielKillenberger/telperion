---
id: species-tuning-harness
title: Species tuning harness
---

## Goal

A species is tuned today through `telperion-jev`'s tuner: a loop that owns the
stepping, calls Jev and a vision model, and hides the generator behind stages.
An agent (or the owner) who wants to move one row, look, and decide has no
tool for it. `tune` is that tool: a native command that validates a row
change before anything grows, grows the tree, measures it, draws it, and keeps
every step in a session it can go back through. It reasons about nothing; the
caller does. It serves the host session conducting a species run and the
owner at a terminal.

## Acceptance Criteria

- **R1 Crate.** `crates/telperion-tune`, binary `tune`, is a workspace member
  depending on `telperion-core` (`json`, geometry) and `telperion-render`
  (native). It has no network dependency, starts no Jev, Firecrawl or vision
  subprocess and no MCP server. Core, render and wasm do not depend on it. It
  has its own suite, `rust-tune`, in `scripts/ci-key.mjs`, `scripts/gate.py`
  and `.github/workflows/tests.yml`. Its source names no species.
- **R2 Reuse.** No stage, check or writer is copied: a row is judged by
  `presets::table::Value::row` and the point by `Family::validate`; rows are
  laid by `params::overlay`; the base is `blend::centroid`; metrics are
  `crates/telperion-core/examples/species_metrics/mod.rs`; stills are
  `telperion_render::{Gpu, Renderer, render, hero_pose, shot_pose, write_png}`
  on one GPU device a process; a point is written and read by
  `presets::values::{write, read}`.
- **R3 Protocol.** Every command prints exactly one JSON object on stdout and
  exits `0` (ok), `1` (refused) or `2` (usage); progress goes to stderr. A
  refusal is `{"ok":false,"error":{"code","path","message","admits"}}`, `path`
  and `admits` null where they do not apply. `tune schema` prints the JSON
  Schemas of the brief, the refusal, the ledger entry and an iteration's
  metrics.
- **R4 `init <session> --brief FILE`.** Creates `.tune/<session>/` (ignored)
  holding `brief.json`, `HEAD`, `ledger.jsonl` and `iter/0/` (`point.values`,
  `patch.json`, `metrics.json`, images). The brief states the base (presets
  and weights), seeds, the target age, targets by metric, reference images and
  sourced rows. An unknown preset, metric or row is refused by name and
  nothing is created; so is a session that exists, a field of the wrong
  shape or stated as null, an id core could not name a variant after, and a
  name the registry could not hold as it is written.
- **R5 `dials [--group G]`.** Lists every row a stage reads
  (`catalogue::entries()` whose `reads` is not empty) with its path, kind,
  unit, bounds, meaning, dormancy text, current value and its span across the
  shipped presets. `--session S` reads the current value at that session's
  HEAD `[inferred]`; without it the value is the baseline preset's, the first
  of `params::CATALOGUE`, where a brief with no `base` also starts.
- **R6 Validation before growth.** `check --set PATH=V` and `patch` refuse,
  before any tree grows and by name: an unknown row; a retired row, with what
  replaced it; a value of the wrong kind; a value off its bounds, with the
  bounds; a relation `Family::validate` refuses; a row no stage reads (a dead
  row); `/age` or `/skeleton/seed`, which the brief states `[inferred]`; and
  a `/traits/wood` row with no source (`--source`, or the row listed in the
  brief's `sourced`). Form, canopy, leaf, material and surface rows need no
  source. An option's value is never the option after it: `--source
  --metrics-only` is a usage error, not a citation.
- **R7 `patch <session> --set PATH=V [--from N] [--note T] [--source S]
  [--metrics-only]`.** Creates the next iteration from HEAD or `--from`:
  metrics for every brief seed at the target age and their mean, the crown
  profile (the crown's width in ten height bands, each as a share of the
  tree's height), each target's status and distance, and the default contact
  sheet (references, current, parent, seed strip; long edge at most 1568 px).
  A build the generator refuses is recorded as an iteration with
  `status: "refused"`, exits `1`, and leaves HEAD where it was `[inferred]`.
- **R8 `eval <session> [--iter N] --views ...`.** Renders the named views
  (`whole`, `bare`, `leaf`, `clay`, `bark`, `crown`, `strip`, `ages`, `sheet`)
  of an iteration, and measures the iteration again when the generator digest
  its metrics were measured under is not this build's.
- **R9 No adapter.** Without a hardware GPU adapter every command that draws
  exits `1` with code `no-adapter`; `--metrics-only` runs complete.
- **R10 History.** `log <session>` lists the iterations; `checkout <session>
  N` moves HEAD; `diff <session> A B` gives the row deltas, the metric deltas
  and one side-by-side image under a single camera.
- **R11 `probe <session> [--rows GLOB]`.** Steps each matching live row once
  each way from HEAD at the first seed and makes no iteration. Each step
  reports how many metrics moved, the three that moved most and every target
  metric as `[before, after]`. A row whose steps move no metric is listed as
  dormant at this point, a row only the draw stage reads as drawn, an
  option that holds no value as unset, and a `/traits/wood` row the brief
  gives no source as guarded, not stepped.
- **R12 `sweep <session> --row PATH --steps K`.** Metrics at K values along
  one row and one strip image of them. A value the generator refuses is
  reported beside the others and left out of the strip. A `/traits/wood` row
  is swept only with a source, as it is patched.
- **R13 `look <session>`.** Writes HEAD as a Studio look,
  `apps/studio/looks/<session>.json`, in the schema `packages/render/look.ts`
  opens.
- **R14 `promote <session> [--dry-run]`.** Writes HEAD to
  `crates/telperion-core/presets/<id>.values` through `presets::values::write`
  over the file as it stands, so its comments and unmoved lines survive; reads
  it back and refuses a file that is not the same family; registers a new id
  under `IN_WORK` and names the format command to run after it; records no
  verdict; and lists the pins expected to move. `--dry-run` writes nothing
  and reports the same. A HEAD whose `/traits/wood` rows differ from the
  preset's file in a row with no source (no patch on the way to HEAD cited
  it and the brief does not list it) is refused with the rows named; the
  reply gives the citation of each such row it does write.
- **R15 Timings.** Measured on the RTX 3080 and recorded in
  `.flow/evidence/species-tuning-harness/`: a metrics-only patch of 3 seeds at
  1 age takes at most 2 s for a tree that builds in under 100 ms, and a default
  patch with its sheet at most 10 s.
- **R16 Recovery exercise.** From `ordinary`, targets measured from the
  shipped `silver-birch` are recovered within 30 iterations using only `tune`;
  the ledger and the final sheet are kept as evidence.
- **R17 Runbook.** `docs/tuning-harness.md` is the runbook and `AGENTS.md`
  points to it.

## Boundaries

- `crates/telperion-jev/src/tuning` stays; its deletion is a follow-up spec
  once a species has landed through `tune`.
- No package version bump and no `CHANGELOG.md` edit: `release/0.3.0` is in
  flight.
- `tune` chooses no step and judges no picture. It records no owner verdict.
- No new generator row, stage or renderer view. `bark` and `crown` are
  `Shot`s of the existing whole view.
- Nothing in `apps/`, `packages/` or `src/` changes; the look file is written
  for the Studio as it reads looks today.

## Decision Context

- **Physiology guard** (owner, from scout `s-499`): the 26 `/traits/wood`
  rows (density, stiffness, leaf mass) move only with a cited source. Counted:
  `traits_wood.rs` declares 26 rows. The guard holds wherever a tree is grown
  at another value of such a row or a preset gains one (review round 1):
  `patch` and `sweep` want `--source` or the brief's `sourced`, `probe` steps
  only the rows the brief lists, and `promote` refuses a physiology row that
  reaches the preset's file with no citation on the way, which is what a
  session for one species started from another's base would otherwise write.
- **Old tuner** (owner): `tune` is built beside `telperion-jev`. The preset
  registration helper in `crates/telperion-jev/src/runner/preset.rs` is not
  moved: it registers under `CATALOGUE` and uses `regex`, where `promote`
  registers under `IN_WORK`, so `tune` carries its own and jev's goes with the
  follow-up.
- **Dead rows.** `catalogue::Info::reads` is empty for a row no stage reads;
  the shipped value files still set such rows (`silver-birch.values`: "the
  engine reads none of them"). `tune` refuses to set one and `dials` omits
  them. Counted by `tune dials`: 433 rows, 350 live, 83 dead.
- **A point is a value file.** `iter/N/point.values` is the grammar the
  shipped presets use, so `promote` writes the family `values::read` returns
  and no second format exists.
- **Generator digest.** `build.rs` hashes the core crate's sources, presets
  and the metrics module (FNV-1a, as `catalogue_identity.rs` does). It names
  the generator a measurement came from; a render-only change leaves metrics
  valid, and a view is drawn fresh on every `eval`.
- **Suite.** `telperion-tune` is its own receipt suite, `rust-tune`, so a
  change to it does not rerun the render suite (about 10 minutes). In CI it
  runs in the `render` job, which already builds the render crate, the way
  `rust-jev` shares the wasm job; a red harness test therefore fails that
  job. `release.yml` is unchanged: the harness is not in the package. CI has
  no hardware adapter, so there the drawing tests check the `no-adapter`
  refusal and every other test runs whole; the pictures are drawn in the
  desk's gate.
- **Step sizes.** `probe` steps a row by its dial's small step where the
  catalogue gives one and by 5 % of its shipped span or bounds otherwise; a
  switch is flipped and a count moves by one.
- **Probe's reply is compact.** A probe of every live row is up to 696 steps
  of 36 metrics each. Each step carries the count that moved, the three
  largest and the target metrics, so the agent that asked can read the reply;
  `sweep` and `patch --metrics-only` give every metric of a chosen row. It
  steps at the first seed only: a full probe at age 40 takes 2 s (measured,
  322 rows), and three seeds would triple it.
- **Target distance.** Zero inside the range; outside, the gap to the nearer
  end over the range's width (over the end's magnitude where the range is a
  point, and the plain gap where that point is zero, so the distance is
  always a number). A session's distance is the largest of its targets'.
- **The brief's age becomes the preset's.** A session is measured at one
  age, so `/age` is the brief's row, never a patch's, and `promote` writes it.
- **One iteration, one number.** A patch takes its number by making the
  iteration's directory, so two patches run at once keep two iterations
  (review round 1); a number nothing was kept under is given back.
- **A registered preset needs `cargo fmt`.** Found by promoting a new id in
  place: the registry compiled and the new preset served as a session's base,
  but rustfmt folds a one-entry `IN_WORK` onto one line, so `cargo fmt
  --check` failed. `tune` starts no program, so `promote`'s reply carries the
  command in `format` and the runbook says to run it.
- **Recovery reading.** The recovery set the birch's 16 stated physiology
  rows first, under `--source`, as a species run sets literature values
  before it fits form; leaf and form rows were then found with `sweep` and
  `probe`. The targets are seven measured numbers, met at iteration 4, and
  again at iteration 5 after master's #188 changed the generator under the
  session and two leaf medians fell just outside. The
  final sheet shows the recovered point is not the birch to the eye: bark,
  twig droop and habit were no target.
- Timings, the recovery exercise and the checks run are in
  [RESULT.md](../evidence/species-tuning-harness/RESULT.md).

## Friction

- **Script tests wait on a build (13 Dec 2026).** `npx vitest run
  scripts/ci-key.test.mjs scripts/gate.test.mjs` took 298 s for 33 tests
  that read no built artifact, because vitest's global setup builds the
  package first. Proposed, for the owner to decide: a vitest project for
  `scripts/` with no global setup. Not built here; it changes the test
  layout, not this spec's harness.
- **Command guard (13 Dec 2026).** The desk's `dcg` hook refused `git -C`
  with a shell variable, `rm -rf` outside `/tmp`, and heredocs holding
  backticks or `shutil.rmtree`; about 15 minutes over the build went into
  rewording commands. A local setup matter: reported, not specced.

## Open Questions

None.
