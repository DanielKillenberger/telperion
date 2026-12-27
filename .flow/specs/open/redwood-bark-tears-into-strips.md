---
id: redwood-bark-tears-into-strips
title: Redwood bark tears into strips
---

# Redwood bark tears into strips

## Goal

The bark of the dawn redwood, coast redwood and giant sequoia tears into long, flat, fibrous strips that lift at their edges, as on real trees. Today it is a net of ridges.

Set by the host for the owner, 27 Dec 2026: pictures first, no pull request before the owner has seen them.

## The cause

The outer bark of these trees holds sheets of long phloem fibre with soft cells between them. The soft cells rupture as the stem swells, so the bark splits along the grain and parts into layers. Bark with few fibres breaks into plates. Sources and what they do not say: `.flow/evidence/redwood-bark-tears-into-strips/RESULT.md`.

## The rule

`/material/barkFibre` (0 to 1) is the share of long fibres in the outer bark. At 0 the plates stand as they are. As it rises they fade, and strips grow in four layers: more of them, wider and longer. It also lets relief stand on a thinner stem (`bark_tearing`) and bends the grain less around knots (`bark_flow`).

## Acceptance Criteria

- **R1:** The dawn redwood at 10, 40 and 100 years is drawn near and close beside photographs, and each picture is looked at. Too regular and too clean is a fail.
- **R2:** Every bark with `barkFibre` 0 is drawn as before, byte for byte, and no species is named in the code.
- **R3:** The strips come in by degree, close at the map's edge, and the processor's map matches the card's.
- **R4:** A young stem sheds short papery flakes that curl. Not met.
- **R5:** The owner accepts the pictures.

## Open

- **Ovals at the foot of an old trunk.** A large root's collar carries its own bark direction up the trunk. It was so before; long strips show it more. Its own spec if the owner wants it.
- **Rows.** The three trees live in the library, not here. The rows used are in the evidence's `rows.json`; the coast redwood's and the giant sequoia's are a first try.
- **Unreal.** The map carries the strips. The material does not read `barkFibre`, so young stems stay smoother there and the grain bends as before around knots.
- **Live check** of the Studio, the forest and three.js before the owner inspects them there.
