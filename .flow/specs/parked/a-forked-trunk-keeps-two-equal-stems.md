---
id: a-forked-trunk-keeps-two-equal-stems
title: A forked trunk keeps two equal stems
---

## Goal

When a trunk's leading bud gives way and a second shoot takes over beside it, a species can say how far that second shoot repeats the trunk, so a tree can carry a few strong, steep, nearly equal stems while its ordinary side branches stay weak.

**Parked on 24 Dec 2026 (host).** R1 was run and the parameter was not needed for the ghost gum: existing rows bring its limbs near the photograph, and adding the parameter on top changed nothing reliably. The condition to take it up again was a species that shows, in pictures, a fork that no rows reach.

**That condition is now met by the teak (24 Dec 2026, evening).** It stays parked until the owner has judged the newest teak and said whether 1.0 waits for it.

## The teak

- Owner, 24 Dec 2026, 15:35: "doesn't fork it's branches and has too many to regular branches directly off the trunk".
- `species/pilot-ten-four` 48d3ef6f8, `.flow/evidence/pilot-ten/DIFFERENCES.md`, "185 Teak", and `185-forks.jpg`: rows can make the limbs fork (try U2: 10 forks a limb for 7, 12 limbs for 16). More than 40 single and joined changes gave neither few limbs at uneven heights nor the photograph's trunk, which parts at about 4 m into two nearly equal leaders. In U2 the thick limbs of seed 1 leave in one bundle between 3.9 and 4.8 m.
- What speaks against a quick answer: R1 below already tried this parameter on an older teak. The numbers passed (2 stems on most seeds) and the picture showed "a bundle of them behind leaves, not a clear fork of two bare stems". So the next step is a trial on the U2 rows, judged by pictures, before anything is built.

## What the trial found

Branch `a-forked-trunk-keeps-two-equal-stems` (c84be0ba6), `.flow/evidence/a-forked-trunk-keeps-two-equal-stems/R1.md` and `LIMBS.md`, 24 Dec 2026:

- The numbers of R1 pass on both species (2 to 4 stems with a first fork below 0.40 on 9 to 11 of 12 seeds at half strength), and the pictures were hardly nearer to the photographs.
- The visible fault was the limbs: straight rods with leaves along their whole length. Five rows changed that on the 180-year ghost gum: `paAgingRate` 0.009 to 0.004, `shootOrthotropy` 0.65 to 0, `sympodialOrderDecay` 0.95 to 0.4, `sympodialAbort` 0.6 to 0.4, `wanderHi` 0.5 to 3.5. Real forks per limb went from 3 to 9 (photograph 5 to 8), the bare share from 0.23 to 0.44 (0.35 to 0.55), leaves in the outer third from 0.37 to 0.73 (0.75 to 0.90).
- Two causes suspected in the code were tested and are not causes: the constant `d_bark_m`, and the connected bend that only the trunk has.

## Acceptance Criteria

- **R1:** Done on the ghost gum and the older teak, see above.
- **R1b:** The same trial on the teak's U2 rows, 140 and 60 years, seeds 1 to 3, beside the photograph: two bare leaders parting low, few other limbs. If the pictures do not show that, the spec is closed with the finding.
- **R2:** One new form parameter, 0 to 1, default 0: how far a shoot that takes over beside a lost leader repeats the axis it came from. The sister's identity is the parameter times the parent's own trunk identity (1 on the trunk, its own degree on a stem that repeats it); side branches never gain an identity.
- **R3:** At 0 every shipped preset is the same to the byte.
- **R4:** It acts by degree, tested on the sister's birth and first years, where steps can be told from the grower's own sensitivity. A tree that bears no sister does not change at any value.
- **R5:** A fork above the ground is joined as a fork, not as a stem with a foot of its own: `convert.rs` and `Segment::early_release` recognise basal births by where they were born, not by having an identity. The existing multi-stem shrub tests pass unchanged.
- **R6:** The parameter is in the schema, the Studio, the authoring tools' lists and the documentation, with its botanical source cited. Growth time and memory of ghost gum, teak and oak are given before and after.
- **R7:** The yearly uprighting in `sag.rs` stays with stems born at the ground.

## Boundaries

- No count of stems anywhere, and no height at which a fork must happen.
- No preset is retuned here.

## Decision Context

- 24 Dec 2026, host: the grower already has a trunk identity by degree (`arena.reiter`); the relay sister always gets 0 (`pipeline/grow/propose.rs`), and only sprouts at the foot of the trunk may carry one.
- The parameter and `sympodialAbort` multiply: at full strength with a loss of 0.6 a ghost gum shrinks to a broom.

## Open Questions

- Should 1.0 wait for this (owner)?
