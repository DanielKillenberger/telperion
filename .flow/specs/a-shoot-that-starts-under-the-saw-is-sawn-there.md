---
id: a-shoot-that-starts-under-the-saw-is-sawn-there
title: "A shoot that starts under the saw is sawn there"
after: [a-cut-holds-on-every-seed]
---

# A shoot that starts under the saw is sawn there

## Goal

A limb is drawn from within the wood that bears it. Where that wood leans, the limb can join it past a cut and yet start under the saw's plane. The cut let such a limb fall whole, because it asked only how far along the bearer it joins. So its inner end stood out of the middle of the fallen piece's face, covered in bark.

After this it is sawn at the plane like any other limb. What lies under the plane stays hidden in the stump, and what lies over it falls.

## What is known

Measured in the core on 30 Dec 2026, on the oak of 25 years and seed 1 whose cut Unreal showed: 200 level cuts from 0.60 to 1.00 m, one every 2 mm. One shoot, 1.6 cm thick, falls whole at every cut from 0.738 to 0.770 m and stands out of the face by 0.4 to 3.6 cm.

## Decision Context

- Host, 30 Dec 2026: such a shoot is sawn at the plane. A test shows the fault first, and another holds that wood over a region with an upper side still falls.
- Host, 30 Dec 2026: the change starts from the branch of `a-cut-holds-on-every-seed`, which changes the same file.
- Builder: a limb is sawn this way only where its middle starts outside the region, enters it by the very plane that cut its bearer, and does so within the bearer's face. Anything else past the cut falls as before.

## Acceptance Criteria

- **R1** On that oak, cut at 0.77 m, no fallen wood stands more than 1 cm out of the trunk's face. The saw's own marks are 7 mm deep.
- **R2** Every limb that joins the trunk over a slab sawn out of it, and starts over the slab's lower side, falls.
- **R3** What stays in the stump stays there when the tree is cut again higher up, and falls when it is cut lower down.
- **R4** The tests of cuts, of stems and of saved trees pass as they are.

## Boundaries

- No triangle is clipped, and no row or species branch is added.
- A limb that starts over the plane and reaches under it with its own thickness still does. That stays in `a-sawn-limb-s-foot-is-cut-and-closed-as-a-solid`.
