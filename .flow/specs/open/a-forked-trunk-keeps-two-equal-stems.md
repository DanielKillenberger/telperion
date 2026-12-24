---
id: a-forked-trunk-keeps-two-equal-stems
title: A forked trunk keeps two equal stems
---

## Goal

When a trunk's leading bud gives way and a second shoot takes over beside it, a species can say how far that second shoot repeats the trunk, so a tree can carry a few strong, steep, nearly equal stems while its ordinary side branches stay weak.

The owner, on 24 Dec 2026, of the real trees beside ours: ghost gum "it has one leader branching off slightly to the side but 4 almost equivalently large branches. we can't match that"; teak "the branch can fork almost vertically"; acacia "real one forks way earlier with multiple lead stems".

## What is known, and how

Measured on `species/pilot-ten` (`.flow/evidence/pilot-ten/FORKS.md` there, 47 tries on two species):

- Low, steep forks are reached by existing rows: first fork below 0.40 of the height on 10 of 12 ghost gum seeds and 11 of 12 teak seeds.
- They come with too many limbs: median 5 stems at least two thirds as thick as the thickest, where the photographs show 2 to 4, and five to ten thinner limbs leave at the same place.
- With `apicalControl` at 0.05 every side branch keeps up; at 0.5 to 0.7 side branches thin out, and the fork sister falls behind with them (no fork below 0.51 on any of 12 trees).

Read in the code on master 714a195aa, not yet tested by a change:

- `pipeline/grow/propose.rs`: the relay sister is born with `pa = parent + relay_pa_frac * pa_step_eff`, `order + 1`, and trunk identity `meta_reiter.push(0.0)`.
- A trunk identity by degree already exists (`arena.reiter`, `extension_with_reiter`, `differentiation_eff`, `clear_mult_reiter_seg`, `relay_prob_eff`, the renewal split in `pass2.rs`, `sag.rs`). Only sprouts at the foot of the trunk can carry it, through `basitony` (`sinks.rs`, `candidate_reiteration`).
- `convert.rs` takes any segment with an identity above 0 whose parent has 0 for a basal birth, with a foot of its own.

Unknown: whether giving the sister the identity is enough. R1 settles it before anything else is built.

## Acceptance Criteria

- **R1:** A trial with the smallest code change that gives the relay sister of a trunk an identity `r` and a birth age of `parent + (1 - r) * relay_pa_frac * pa_step_eff`, on the ghost gum and teak rows of `species/pilot-ten`, 12 seeds each, `r` at 0, 0.5 and 1, with `apicalControl` at 0.05, 0.3 and 0.5. The table gives, by the measuring function of `FORKS.md`, the first fork's height, stems at least two thirds as thick, their angle, and the number and mean thickness of the other limbs leaving within a tenth of the height of the fork. The builder reports this table and one picture sheet to the host before building R2 to R6. If no setting gives 2 to 4 stems with a first fork below 0.40 on at least 8 of 12 seeds and thinner side limbs than today's best, the spec stops there with the finding.
- **R2:** One new form parameter, 0 to 1, default 0: how far a shoot that takes over beside a lost leader repeats the axis it came from. The sister's identity is the parameter times the parent's own trunk identity (1 on the trunk, its own degree on a stem that repeats it), so forks fork again by the same rule and side branches never gain an identity.
- **R3:** At 0 every shipped preset is the same to the byte.
- **R4:** It acts by degree. Walking the parameter from 0 to 1 in small steps moves the sister's length and thickness without a jump, on at least four seeds; a tree whose leader is never lost (`sympodialAbort` 0) does not change at any value.
- **R5:** A fork above the ground is joined as a fork, not as a stem with a foot of its own: basal births are recognised by where they were born, not by having an identity. A tree with both basal stems and forks draws both correctly, and the existing multi-stem shrub tests pass unchanged.
- **R6:** The parameter is in the schema, the Studio, the authoring tools' lists and the documentation, with its botanical source cited; the generated documents are regenerated. Growth time and memory of ghost gum, teak and oak are given before and after.

## Boundaries

- No count of stems anywhere, and no height at which a fork must happen: the number comes from how often the leader is lost and what the stems can feed.
- No preset is retuned here; the species builder does that afterwards.
- Leaves gathered at limb ends, and crooked limbs, are separate findings.

## Decision Context

- 24 Dec 2026, host: chosen over a second apical-control parameter for side branches, because the grower already has the trunk identity by degree and only its birthplace is restricted (`docs/principles.md`, third botanical check: relax an artificial restriction before adding an organ). The term for a shoot repeating the whole axis it came from is reiteration; the builder cites the source it reads.
- 24 Dec 2026, owner's standing rule: when a species cannot be reached by its rows, the finding becomes a spec in this repository.

## Open Questions

- Whether the sister should also start with a larger share of the first flush as the parameter rises. R1 reports the sister's share at birth so the host can decide.
