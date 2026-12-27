# Sorting the faults: an ending for each

This step runs after both judges have answered. The judges look at pictures only and never read this file. Whoever sorts is neither the maker of the tree nor one of its judges, never changes a fault or its weight, and says nothing on whether the tree is good enough.

Take every fault in `<run>/faults.json` that has no `ending`. Where a judge or an earlier round has named the same fault already, write `"same_as": <its id>` and no ending. A mended fault that a later round names again is open again: its new entry takes `same_as` and, once it is settled, an ending of its own. Notes need nothing. Give each fault one answer.

| `ending` | When | Write beside it |
|---|---|---|
| `mended` | a change was kept, and the new picture shows the fault gone | `rows`: `{"/a/row": [from, to]}`. For a misleading card (P), `card`: what the new one shows |
| `engine gap` | `gap.py check` says "engine change", or an open or parked spec has it | `spec`: its name |
| `defect` | what is already built does not work, or a parameter that should act changes nothing | `report`: where it is reported, with its picture |
| `not a fault` | the photograph contradicts the judge | `photograph`: its file, from the run folder; `shows`: what it shows instead |
| none: the fault is open | repairable, or not known yet | `next`: the move or the one try that would settle it |

A fault whose target is a number may also carry `target` and `measured`.

**Repairable.** Name the parameters, today's values, the bounds and the direction. Say whether a picture has shown it or it is still to be tried. Check first that a parameter which looks useless is not merely asleep: `docs/parameters.md` says under "dormant" what wakes it.

**The photograph comes before the judge.** Both judges can ask for the same wrong thing: for the teak they ask for spreading limbs although the photographs show steep ones.

**What stops the tree** has the same three names here as in the form for people (`.github/ISSUE_TEMPLATE/1-tree.yml`):

| Reason | Here |
|---|---|
| No setting for it | an engine gap whose `proposal` is a new row |
| A setting stops too early | an engine gap whose `proposal` is a row that exists, with the range it needs |
| A setting does the wrong thing | a defect |

`gap.py file` writes the reason into the spec. In the report of a defect, write it yourself.

When in doubt whether it is a gap, it stays open. A parameter nobody has tried never proves that parameters cannot do it.

A parameter that should act and changes nothing looks like an engine gap, because the extreme is tried and the tree does not move, but the missing cause is there and only unread.

## Proof for an engine gap

Start a `tune` session of the species (`docs/tuning-harness.md`), write `gap.json`, let `python3 -I scripts/tree-check/gap.py try gap.json` grow the tries, look at the pictures, then fill in the rest:

| Field | What it holds |
|---|---|
| `title` | what a tree should be able to do, for every species |
| `tree` | species with its number, age and seeds |
| `fault` | letter, severity and the judge's words: `W:major:...` |
| `session`, `from` | the tune session and the iteration the tries start from |
| `rows` | every parameter that could plausibly do it: `row`, `why` it does not reach the tree, `source` for a `/traits/wood` row; `try` adds `tries` |
| `rows[].awake`, `rows[].flat`, `rows[].seen` | only when asked: why a row that did nothing is not asleep; why two values may give one tree; what a row of colour or shading changed in the pictures |
| `picture`, `view` | the iteration that comes nearest, and the picture in its folder that shows the fault, if not `sheet.png` |
| `against` | only where two needs pull against each other: `fault`, the one that gets worse as the first is mended, and `picture`, the iteration that mends it instead. One gap, with both tries as its proof |
| `missing` | what the plant lacks in its own terms: a growth cause, an organ or a material rule |
| `proposal` | `row`, `meaning`, `unit`, `low`, `high`: continuous, asleep at 0, for every tree, never a species. For a row that stops too early: that row, which is then among `rows` too, and a range that holds its own and reaches further |
| `cause`, `organ`, `seeds` | the three botanical questions of `AGENTS.md`: a cause and not a shape or a count; could an existing organ do it if a restriction were lifted; do different seeds still differ |
| `acceptance` | the test that is red today |
| `known` | the nearest specs by name: `same`, or why it is not the same gap |

Every row is tried at both ends and at two values between, one row at a time. A try the generator refuses counts as tried. Where the fault needs two rows together, set the first in an iteration of its own and start from there. Code checks that the proof is complete, not that it is right: read `why` against the pictures.

## Where it goes

`gap.py file` writes on the branch at hand and publishes nothing.

- **An open or parked spec has it**: one dated line in its Decision Context with the tree, the fault and where the evidence is. The spec's cause must explain this fault; if that is only likely, the fault stays open. If its criteria would leave this species out, add that by hand.
- **No spec has it**: one new spec in `.flow/specs/open/`, however many species show it. The next species with the gap joins it by naming it `same`.

A gap whose spec exists already may be sorted by naming the spec, without new tries. This step builds nothing.
