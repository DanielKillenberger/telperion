---
id: a-shoot-that-starts-under-the-saw-is-sawn-there
title: "A shoot that starts under the saw is sawn there"
after: [a-cut-holds-on-every-seed]
---

# A shoot that starts under the saw is sawn there

## Goal

A limb is drawn from within the wood that bears it. Where that wood leans, the limb can join it past a cut and yet start under the saw's plane. The cut let such a limb fall whole, because it asked only how far along the bearer it joins. So its inner end stood out of the middle of the fallen piece's face, covered in bark.

After this it is sawn there. Its foot stays as wood inside the stump, and what lies over the plane falls. Both halves end in the bearer's own face, which hides them, so the foot gets no face of its own.

## What is known

Measured in the core on 30 Dec 2026, on the oak of 25 years and seed 1 whose cut Unreal showed: 200 level cuts from 0.60 to 1.00 m, one every 2 mm. One shoot, 1.6 cm thick, falls whole at every cut from 0.738 to 0.770 m and stands out of the face by 0.4 to 3.6 cm.

## Decision Context

- Host, 30 Dec 2026: such a shoot is sawn at the plane. A test shows the fault first, and another holds that wood over a region with an upper side still falls.
- Host, 30 Dec 2026: the change starts from the branch of `a-cut-holds-on-every-seed`, which changes the same file.
- Host, 30 Dec 2026: the foot stays in the stump as wood and gets no face, so `a_sawn_twig_grown_again_is_as_thick_as_it_was` stays as it is.
- Builder: a limb is sawn this way only where its middle starts outside the region, enters it by the very plane that cut its bearer, and lies within the bearer's face there with all its slanting width. A bearer that lies nearly along the cut hides none, since its face is drawn askew. Anything else past the cut falls as before.
- Builder: a foot ends level, as high as the bearer's face stands where it lies. The triangles of a thin shoot are up to 13 cm long there, so its cut looks as far along it as its next rings. Without that, the foot's end came out square to the shoot and stood 9 mm out of the stump as an open ring.
- Builder: nothing hangs on a foot. What it bore falls.
- Builder: a later cut that leaves the bearer as it stands leaves its feet too, even one that reaches into the stump and through a foot.
- Review, declined: on the stump a foot keeps the wind limb of its shoot. So does every sawn stub in the C library; only a fallen piece is told where its limbs were parted.
- Review, declined: a shoot may have a joint less than 0.1 mm before the cut and bend there from steep to almost level. Its slant is then read before the joint, and its end could reach past the face. That takes a cut within 0.1 mm of a sharp bend; the shoot would show an open edge there, where before this change it stood out whole.

## Acceptance Criteria

- **R1** On that oak, cut at 0.77 m, no fallen wood stands more than 1 cm out of the trunk's face, and each half of a foot ends within 1 mm of it.
- **R2** Every limb that joins the trunk over a slab sawn out of it, and starts over the slab's lower side, falls.
- **R3** What stays in the stump stays there when the tree is cut again higher up, and falls when it is cut lower down.
- **R4** The tests of cuts, of stems and of saved trees pass as they are.

## Boundaries

- No triangle is clipped, and no row or species branch is added.
- A limb that starts over the plane and reaches under it with its own thickness still does. That stays in `a-sawn-limb-s-foot-is-cut-and-closed-as-a-solid`.
- A foot that would reach past the edge of the bearer's face is not sawn: such a limb falls whole, as before, but for the sharp bend named above.
