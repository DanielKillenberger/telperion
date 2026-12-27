---
id: redwood-bark-tears-into-strips
title: Redwood bark tears into strips
---

# Redwood bark tears into strips

## Goal

The bark of the dawn redwood, coast redwood and giant sequoia tears into long, flat, fibrous strips that lift at their edges, as on real trees. Today it is a net of ridges.

Set by the host for the owner, 27 Dec 2026: pictures first, no pull request before the owner has seen them.

Owner, 27 Dec 2026, on the pictures: "holy yes i want the new redwood bark. that is awesome!" The rule is taken as it stands.

## The cause

The outer bark of these trees holds sheets of long phloem fibre with soft cells between them. The soft cells rupture as the stem swells, so the bark splits along the grain and parts into layers. Bark with few fibres breaks into plates. Sources and what they do not say: `.flow/evidence/redwood-bark-tears-into-strips/RESULT.md`.

## The rule

`/material/barkFibre` (0 to 1) is the share of long fibres in the outer bark. At 0 the plates stand as they are. As it rises they fade, and strips grow in four layers: more of them, wider and longer. It also lets relief stand on a thinner stem (`bark_tearing`) and bends the grain less around knots (`bark_flow`). A papery skin, with lenticels or peeling curls, has no fibrous layer under it, so there all of this goes to sleep.

## Acceptance Criteria

- **R1:** The dawn redwood at 10, 40 and 100 years is drawn near and close beside photographs, and each picture is looked at. Too regular and too clean is a fail.
- **R2:** Every bark with `barkFibre` 0 is drawn as before, byte for byte, and no species is named in the code.
- **R3:** The strips come in by degree, close at the map's edge, and the processor's map matches the card's.
- **R4:** The owner accepts the pictures. Met on 27 Dec 2026.

## Later work

Two pieces the owner's yes leaves for their own specs:

- **Papery flakes on young stems.** At 10 years a real stem sheds short papery flakes that curl away. Ours shows streaks and a few flat strips. One map serves every age, so this needs its own rule.
- **Ovals where big roots climb the trunk.** A large root's collar carries its own bark direction up the trunk. It was so before; long strips show it more.

## Open

- **Rows.** The three trees live in the library, not here, and get their rows only once the rule is live: `.flow/evidence/redwood-bark-tears-into-strips/rows.json`. The coast redwood's and the giant sequoia's are a first try.
- **Unreal.** The map carries the strips. The material does not read `barkFibre`, so young stems stay smoother there and the grain bends as before around knots. The C interface gives it no number yet: it comes with the material that reads it.
- **Live check** of the Studio, the forest and three.js before the owner inspects them there.
