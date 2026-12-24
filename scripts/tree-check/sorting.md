# Sorting the faults: parameters, engine, or not known yet

This step runs after both judges have answered. The judges look at pictures only and never read this file. Whoever sorts is neither the maker of the tree nor one of its judges, never changes a fault or its weight, and says nothing on whether the species passes.

Take every fatal or major fault in `to_sort` of `<run>/result.json`. Two judges on the same fault count once. Leave minor faults out: they are notes for the owner and refuse nothing. Give each fault one answer.

1. **Repairable.** Name the parameters, today's values, the bounds and the direction. Say whether a picture has shown it or it is still to be tried. Check first that a parameter which looks useless is not merely asleep: `docs/parameters.md` says under "dormant" what wakes it.
2. **Needs an engine change.** Only when `gap.py check` says so. It asks for the proof below.
3. **Not known yet.** Name the one try that would settle it. Files nothing.

When in doubt between 2 and 3, it is 3. A parameter nobody has tried never proves that parameters cannot do it.

A plain defect in what is already built is none of the three: it goes out as an ordinary bug report with its picture. A parameter that should act and changes nothing is such a defect. It looks like an engine gap, because the extreme is tried and the tree does not move, but the missing cause is there and only unread.

## Proof for an engine change

Start a `tune` session of the species (`docs/tuning-harness.md`), write `gap.json`, let `telperion-heavy 4 --share -- python3 -I scripts/tree-check/gap.py try gap.json` grow the tries, look at the pictures, then fill in the rest:

| Field | What it holds |
|---|---|
| `title` | what a tree should be able to do, for every species |
| `tree` | species with its number, age and seeds |
| `fault` | letter, severity and the judge's words: `W:major:...` |
| `session`, `from` | the tune session and the iteration the tries start from |
| `rows` | every parameter that could plausibly do it: `row`, `why` it does not reach the tree, `source` for a `/traits/wood` row; `try` adds `tries` |
| `rows[].awake`, `rows[].flat`, `rows[].seen` | only when asked: why a row that did nothing is not asleep; why two values may give one tree; what a row of colour or shading changed in the pictures |
| `picture`, `view` | the iteration that comes nearest, and the picture in its folder that shows the fault, if not `sheet.png` |
| `missing` | what the plant lacks in its own terms: a growth cause, an organ or a material rule |
| `proposal` | `row`, `meaning`, `unit`, `low`, `high`: continuous, asleep at 0, for every tree, never a species |
| `cause`, `organ`, `seeds` | the three botanical questions of `AGENTS.md`: a cause and not a shape or a count; could an existing organ do it if a restriction were lifted; do different seeds still differ |
| `acceptance` | the test that is red today |
| `known` | the nearest specs by name: `same`, or why it is not the same gap |

Every row is tried at both ends and at two values between, one row at a time. A try the generator refuses counts as tried. Where the fault needs two rows together, set the first in an iteration of its own and start from there. Code checks that the proof is complete, not that it is right: read `why` against the pictures.

## Where it goes

`gap.py file` writes on the branch at hand and publishes nothing.

- **An open or parked spec has it**: one dated line in its Decision Context with the tree, the fault and where the evidence is. The spec's cause must explain this fault; if that is only likely, the answer is "not known yet". If its criteria would leave this species out, add that by hand.
- **No spec has it**: one new spec in `.flow/specs/open/`, however many species show it. The next species with the gap joins it by naming it `same`.

A gap whose spec exists already may be sorted by naming the spec, without new tries. This step builds nothing.
