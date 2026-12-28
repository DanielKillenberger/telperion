---
id: a-felled-tree-cracks-hinges-lands-and-breaks-like-wood
title: A felled tree cracks, hinges, lands and breaks like wood
---

## Goal

The owner, 28 Dec 2026: "are we properly simulating the crack and fall? and also bending of branches against the ground?"

Today, read in the code on 28 Dec 2026:

- **Crack:** not simulated. At the last blow or at once with a saw, the piece is free. The torn face is drawn, but no wood holds the tree back while it tips.
- **Fall:** in Unreal the piece is a rigid body with its real weight and centre of mass, and capsules along its limbs. It does not turn on its last wood first. In three.js the engine hands over the piece and its mass; the example turns it on a hinge by a fixed rule. Our own forest renderer turns the tree on a hinge as a rod under gravity.
- **Branches on the ground:** in Unreal limbs bend against ground planes with friction. The bend is limited to 66 degrees for every limb whatever its thickness, so an old oak's trunk bent like a hose. That fault is mended in the current Unreal work, not here.
- **Breaking on landing:** not simulated. Boughs bend and never snap.

## Acceptance Criteria

- **R1 The hinge.** A tree cut from one side tips slowly over the wood that is left, which bends, tears and then lets go. How long it holds follows the width of that wood and the species' wood, by degree; a clean cut right through leaves none. The torn wood is seen on both faces.
- **R2 The fall.** The tree speeds up as a real one of its height does, against the formula for a falling rod, and its crown is held back by the air.
- **R3 The landing.** Thin boughs flatten and spring back, thick ones carry the trunk, those loaded beyond their wood's strength snap where the load is highest, with a broken face. The trunk stays straight and comes to rest without sinking in or trembling.
- **R4 One law, every engine.** The hinge, the strength and the breaking come from the core, so Unreal and three.js behave alike. A game may still drive the fall itself.
- **R5 Cost.** No frame over 33 ms for an oak of 60 years on the RTX 3080, and nothing for a tree that stands.
- **R6 Seen.** A birch, an oak and a spruce felled, filmed in the running engines and looked at beside films of real fellings.

## Boundaries

- Sound is the game's. The core may say when wood cracks, lets go and lands, so that a game can play it.
- Trees that lodge in their neighbours are not part of this.

## Decision Context

- Written by the host from the owner's question. Parked: whether it comes before or after 1.0 is the owner's call. The host advises after the current Unreal cut work.

## Open Questions

- When should this be built? (owner)
- Which published strengths of green wood are used for hinge and boughs?
