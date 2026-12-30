# The tree maker

`tune serve` lets an agent make the tree of a named species from its target
sheet and photographs in one to five minutes. The server fits every number,
draws and keeps the record; the agent only looks at pictures and names what is
wrong and why. It is the way every species of the library is made. To step one
tree by hand use `docs/tuning-harness.md`; `scripts/tree-check` judges a
finished tree.

```sh
cargo build --profile ci -p telperion-tune        # target/ci/tune
bash scripts/tree-maker.sh                        # the server for one agent, over stdio
bash scripts/tree-maker.sh --learn                # after the engine changed: read every start again
bash scripts/tree-maker.sh --refit all            # then: fit every finished tree again
bash scripts/tree-maker.sh --learn --ship apps/studio/maker/starts   # both that and the page's starts
```

The agent is `.claude/agents/tree-maker.md`: give it a slug and nothing else.
Any MCP client can stand in for it, because `begin` tells the steps
(`crates/telperion-maker/src/instructions.md`).

## The five tools

| Tool | What the agent gives | What it gets |
|---|---|---|
| `begin` | the slug | the photographs, the facts, the known trees to start from |
| `start` | one start or a blend, whose bark, whose leaves, whose timber, what only a photograph shows | look 1, every measure beside its range |
| `causes` | the faults, as causes in plain words | the parameters that act on each, where each stands and what moving it did |
| `improve` | moves by tenths of a parameter's working range, or a named colour | the next look |
| `finish` | the best look, how each part of it stands, the gaps, the faults left | the recipe, the record, the severe faults a number sees and what the maker believes |

A look is one picture: photograph, the tree at two seeds and photograph at one
scale, and below them trunk, bark, a spray and leaves. A tree gets six at most.

## What the maker believes

`finish` ends in one line, kept in the record as `belief`:

| Belief | When |
|---|---|
| `ready` | habit, crown, leaves, bark and fruit each look right, and no number is far off |
| `second look, because …` | a part is off, or a number is, that another making might mend; or nobody has seen the tree since a refit |
| `not reached, because …` | all else is right, but the engine has no such part: the gap is named. A tree that cannot bear the flowers or fruit asked of it is this whatever else is off |

The agent is asked of each part whether somebody who knows the species takes it
for the plant's. Asked for faults it finds some in every tree, and nothing is
ready. It is one look by the tree's own maker: a tree that is `ready` is still
seen by somebody before it is published.

## What the server does by itself

- **Aims.** Each number of the sheet becomes a range: the middle of measured
  trees where there are any. A size known only of the grown plant is used as it
  is and told as an estimate. Trunk and crown widths of a forest are left out,
  since the maker's tree stands alone, and so are angles of fronds and inner
  canes, which no measure reads. A share read off a photograph counts half; how the
  limbs stand counts whole. A number that is null is left free.
- **The age.** A start that stands bare at the age asked is grown younger, at
  an age it is well in leaf at. The reply tells it as a gap, and the record
  keeps both ages.
- **The start.** What a sheet does not say, the tree keeps from its start: how
  full the crown is, whether its masses lie round or in layers, how stout its
  trunk is, how finely it branches, how its leaves hang. Bark, leaves
  and flowers each come whole from one start, never mixed, and may come from
  different ones. Where the sheet has a blade's length and width, the leaves take
  their proportion from it, else from what the agent reads off the leaf
  photograph; a slimmer needle then stands closer to the next. A bark keeps its number of ridges round the new trunk, since
  wood no thicker than a ridge shows none, unless it is told to be kept.
- **Flowers and fruit.** Named with their time of year, size and colour, they
  hang on the second tree of a look, which is closed in on in that season; a tree
  given both stands whole in flower and close by in fruit. A fruit takes its
  species' own time: `fruit` has when the tree flowers, when it hangs ripe (`at`)
  and when the last have fallen (`until`). With the harvest alone the flowers are
  set back by the start's own time, and the look says that this is a guess. Name the colour of a ripe
  cone too: one left unsaid is a cherry's red. Fruit and cones are asked of every tree: `start` is refused without them or the
  reason why the tree shows none, `season` or `unseen`. A tree that bears
  nothing though it was asked to, as every palm does, is told at that look, and
  ends as not reached whatever else its maker says of it. One that bore at another
  look has only lost it to a move, and is told that.
- **A dropped connection.** After every look the server writes the tree as it
  stands to `made/<n>/state.json`. The next agent that calls `begin` for the
  species gets all its looks and goes on from the last, with the looks and seconds
  already used counted; a look still being drawn is waited for, up to half a
  minute; `anew` starts over. `finish` asked again just the same, also over a new
  connection, answers what it answered and writes nothing. One agent works in a
  folder at a time, in whatever process: it holds the file `taken` locked. A tree left by another build of the engine is not taken
  up.
- **Layers.** A crown of the right width, height and sky can still be a
  cedar's shelves in place of an oak's round masses: `layers` tells them apart by
  how far the leaves round a leaf reach up beside how far they reach out.
- **A mix beats its parts, or goes.** Between two trees of unlike build may stand
  one of neither's, all whips, which no solving mends. So a mix and each of its
  parts alone are fitted for a fifth of the time each, and the nearest goes on.
- **Lone shoots.** `shoots` is the share of the outline too thin to be a mass.
  It is held to what the start has, or the whippier of two starts, since a tree
  between two may throw whips neither has.
- **A start fitted by hand.** Foliage is fitted close up, on a young tree. Limb
  angles are fitted only on a grown one, and the two never on the same tree of ten
  years: a hinoki whose limbs were set beside its shoots at that age looked right
  close by and grew into a bare skeleton. To give an older start new
  foliage, keep its limb and form rows, and bring over only the shoot's own rows
  and how twigs reach and hang.
- **Weeping.** A tree told to weep (`twig_hang_deg`) is held to that before its
  limb angles: half of what leaves its trunk hangs too.
- **Made new.** Here a species never starts from the build of its own earlier
  tree, where one is among the starts; its bark, leaves or flowers may be taken.
  The website lets it, for its visitors want the tree they know.
- **A blade's length** is set before all else and no other measure may move it.
- **Compound leaves.** `leaflets` sets count, axis, a leaflet's length and fan
  together at `start`: a count without an axis draws one blade, and a leaflet as
  long as another tree's leaf reads as one. No measure moves its length after. A
  leaf divided twice comes only with the leaves of a start that has such.
- **Two seeds, two trees.** `seeds_apart` is held above 0.03 like any other aim.
- **The solver.** It first grows one tree towards each other start, unless the
  tree is heavy, and begins from the best. It knows from a sweep what each parameter does to each start,
  steps to where all aims should be met, grows two seeds, proves the two best tries
  at four more, since the best of many at two is mostly the luckiest, corrects itself and
  repeats for about 16 seconds, 8 after a move, and three times that for a heavy tree;
  after 190 seconds of its own time, waits for the card not counted, no further look is begun;
  the first three rounds may take twice as long on a busy computer, but for a heavy tree. It stays near
  the start and hardly moves what the agent moved, nor how twigs carry the leaves, nor a leafy shoot's length and leaf. A size may leave what the known
  trees span by half that range, any other parameter by a tenth. It opens no structure the tree lacks: what
  a leaf is made of, and any row whose first step from zero changes the trunk or
  the number of leaves by more than half, as a palm's rosette does to an oak, is
  the agent's to open. So is the chance of a second leader or of stems from the
  foot, where the start has none.
- **Lowest limbs.** A start whose lowest limbs stand steeper than asked has its young
  side shoots opened before the first fit; a fit alone hardly brings them down.
- **Colours.** Bark and leaves are matched to the photographs, or to the colour
  the agent names, as they come out in the drawn picture. A bark told to be kept
  (`keep_bark`) stays as its start has it: neither its colour nor its size is
  fitted, and no bark row can be moved.
- **Twigs told to be kept** (`keep_twigs`) stay as their start has them: how long
  they are, how they hang, and the leafy shoots on them. It is for a start whose
  foliage was fitted close up. A solver asked for a closed crown draws twigs and
  shoots out to close it, which looks right from afar and like strings close by.
- **Physiology** (`/traits/wood`) is never moved, since the maker holds no
  source for it. It comes whole from the start the agent names as the nearest
  timber (`wood`), and `start` without one is refused; a leaf's own rows among
  them, how long it lives, its mass dry and wet and what it breathes, come with
  the leaves. No row is set that
  the catalogue does not list as live, and the few the server names itself it
  finds by the field they move, so a parameter added or renamed is met without a
  change here. A whole group moved, as `/traits/form`, is not.

## The species folder

`$TELPERION_SPECIES`, `~/.cache/telperion-species` where unset, outside the
repository because it holds photographs.

```
<slug>/target.json      age_asked, start, diagnostic, numbers, photographs, target
<slug>/<photograph>     the files `photographs` names
<slug>/made/<n>/        one making: begin.jpg, look-<n>.jpg, family.json, record.json
_starts/<id>.family.json    an accepted tree others may start from
_starts/*.sweep.json        what each parameter does to it, by generator
```

`numbers` holds `height_m`, `crown_width_m`, `crown_width_share`,
`trunk_diameter_m`, `clear_trunk_open_share`, `clear_trunk_open_m`,
`stem_count`, `limb_angle_low_deg`, `_middle_deg`, `_high_deg` and
`leaf_length_m`. Each is null or `{low, high, aim, unit, at_age, basis, source,
context}`; one of `low` and `high` may be null. `family.json` is a document any
Telperion entry opens. `record.json` holds the start, every look with its moves,
the aims with what was reached, the gaps and the time each part took.

## One server, many agents

The first `serve` starts a host for this build and this folder, and every later
one joins it, so the starts are read once and memory is paid once. It leaves ten
minutes after its last agent.

A start whose file in `_starts/` changes, comes or goes is read again when the next
tree is begun; the host need not be stopped for it. A tree under way keeps the
starts it began with, unless its agent is lost: whoever takes it up goes on with
those of today.

- **Memory.** The script holds it to `TREE_MAKER_MEMORY` (6 GB), and it runs on
  `TREE_MAKER_THREADS` (8). Agents that grow at the same moment share threads
  and memory evenly, so a shrub does not wait for a forest tree.
- **Each tree the solver tries grows in a process of its own**, the first to go
  where memory runs out: a tree that blows up is one lost try, and the other
  agents work on. The trees of a look are built in the host, at sizes tried.
- **The graphics card** is opened for one look and given back, so it keeps no
  memory in between, and one host draws at a time. The record tells how long a
  making waited for other programs on it.
  `TREE_MAKER_CARD_LOCK` names the lock file where other programs share one. To keep every host off it for a while:
  `flock $XDG_RUNTIME_DIR/telperion-tree-maker.card COMMAND`.

On a Mac the server runs the same, but for the memory limit, which needs systemd:
there nothing stops a tree that outgrows the memory. Four trees at once took
1.2 GB (28 Dec 2026).

## Many species in a row

`.flow/evidence/the-tree-maker-is-ready-for-a-series/SERIES.md` is the order,
the likely easy ones first and those that lack an engine part last.
`~/.cache/telperion-species/_tools/series_page.py` writes the page that shows
each tree large beside its photographs with what its maker believes; with
`--watch` it fills while the series runs. It is kept beside the photographs.

## In the page

The website's AI client makes trees with the same library in the visitor's tab,
without sheets, photographs or files (`docs/remote-mcp-deploy.md`, "Tools"). It
takes its starts and their readings from `apps/studio/maker/starts/`.

## When the engine changes

1. `bash scripts/tree-maker.sh --learn --ship apps/studio/maker/starts` is all the starts need, also after a new
   rule of growth: it reads what each parameter does to each of them anew and
   draws the picture of them all, in about ten minutes (27 Dec 2026) and one wait
   for the card per row of five starts. Until it has, the
   solver begins from the older reading and corrects itself as it goes.
   The accepted trees it ships are the library's (`_starts/*.family.json`), so a library behind the page
   would undo what the page's trees have gained: the page's are the source. Copy each `.tree.json` over its
   fellow first, in a copy of the library. Afterwards `git diff` names no `.tree.json`, and no tree is new
   that nobody meant to add.
2. `bash scripts/tree-maker.sh --refit all` fits every finished tree to its own
   aims again, without an agent, and writes a new making beside the old one with
   its picture. It ends with an error that names every tree it could not fit.

A tree whose refit still misses an aim, or whose picture no longer looks like
the plant, is made again by an agent.
