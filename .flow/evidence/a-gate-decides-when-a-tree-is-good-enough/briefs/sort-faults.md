# Sorting the faults: parameters, engine, or not known yet

This step runs after both judges have answered. The judges look at pictures only and never read this file. Whoever sorts is neither the maker of the tree nor one of its judges, never changes a fault or its weight, and says nothing on whether the species passes.

Take every fatal or major fault either judge named. Two judges on the same fault count once. Leave minor faults out. Give each fault one answer.

1. **Repairable.** Name the parameters, today's values, the bounds and the direction. Say whether a picture has shown it or it is still to be tried. Check first that a parameter which looks useless is not merely asleep: `docs/parameters.md` says under "dormant" what wakes it.
2. **Needs an engine change.** Only with the whole proof below, or when an existing spec already names the missing thing.
3. **Not known yet.** Name the one try that would settle it. Files nothing.

When in doubt between 2 and 3, it is 3. A parameter nobody has tried never proves that parameters cannot do it.

A plain defect in what is already built is none of the three: it goes out as an ordinary bug report with its picture.

## Proof for an engine change

- Every parameter that could plausibly do it, with its bounds and why it fails.
- At least one try drawn at the extreme: species, age, seed, the values set, what was measured, the picture.
- What is missing in the plant's terms: a growth cause, an organ or a material rule.
- A proposed continuous parameter, asleep at 0, for every tree. Never a species branch.
- The three botanical questions in `AGENTS.md`: is it a cause and not a shape or a count; could an existing organ do it if a restriction were lifted; do different seeds still differ.

## Where it goes

Search `.flow/specs/open/`, `.flow/specs/parked/` and `.flow/specs/` on master by the missing thing, not by the species.

- **A spec has it.** Draft one dated line for its Decision Context: date, species with number, the fault in the judge's words, measured numbers, where the evidence is. The proof is not repeated, but the spec's cause must explain this fault; if that is only likely, the answer is "not known yet". If the spec's criteria would leave this species out, say so in the line.
- **No spec has it.** Draft one spec, however many species show it, with the proof in its Background.

Drafts go to the parent, who publishes them. This step builds nothing.

## Known gaps on 23 Dec 2026

| Missing | Spec |
|---|---|
| moss as a value of the species | open, `moss-on-bark-follows-the-species-and-its-site` |
| prickles on bark | open, `a-trunk-can-carry-spines` |
| leaves drawn at their set length | open, `a-leaf-is-drawn-at-the-length-its-species-gives-it` |
| one-blade fan leaf | open, `a-fan-palm-s-leaf-is-one-blade-that-splits-part-of-the-way` |
| bark strips that stand off and curl | parked, `physical-3d-detached-curling-bark-strips` |

## Answer

One row per fault: species; fault as the judge put it; who named it; answer; parameters or missing thing; what shows it, or the try that would.
