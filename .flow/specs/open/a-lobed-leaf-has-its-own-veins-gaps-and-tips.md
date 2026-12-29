---
id: a-lobed-leaf-has-its-own-veins-gaps-and-tips
title: A lobed leaf has its own veins, gaps and tips
---

## Goal

A leaf whose main veins leave the stalk together can be drawn as its species has it: how many main veins, how far the blade stays open between them, and how blunt its tips are. Today `/element/palmate` gives exactly seven pointed rays 27 degrees apart, a Japanese maple, and side lobes along a midrib are always round, an oak. A fig, a plane, a sycamore or a sweetgum can only borrow one of the two, so their leaves are wrong at first sight. About ten of the 200 species of 1.0 need the veins and the filling, three more the veins alone, and five the tips.

## Acceptance Criteria

- **R1** `mainVeins`, 1 to 11: how many main veins leave the stalk. Between two odd numbers the outer pair grows out of the stalk by degree. The veins and the shading follow the outline, as today.
- **R2** `lobeDepth` also says how far the blade stays open between the main veins. At nought the blade is whole, as a redbud's.
- **R3** `lobeBluntness`, 0 pointed to 1 round, for rays and side lobes alike.
- **R4** The Japanese maple draws as today to the byte, and so does every shipped preset and start with no lobes or with side lobes only. Where one leaf has both rays and side lobes, the change is shown and is small.
- **R5** A tree saved before this opens with the leaf it had, within R4.
- **R6** A walk along each row, and from a whole blade to a deeply cut one, shows no jump in outline or area.
- **R7** The outline is one law in both places that draw it, `margin.rs` and `leaf_bake.wgsl`, and a test holds them together.
- **R8** Leaves of the common fig, London plane, sycamore maple, sweetgum, northern red oak and eastern redbud beside photographs, near, from parameters alone. Judged by the host.
- **R9** The leaf's triangles and the size of its baked picture do not grow, or the growth is measured and stated.

## Boundaries

- No leaf type to choose and no species branch.
- Not the tulip tree's outline: its veins run along a midrib.
- No separate leaflets: the palm hand makes those.

## Decision Context

- Read in the code by the builder on 29 Dec 2026: seven rays, 27 degrees apart, fixed lengths, always pointed; side lobes always round; at full `palmate` `lobeDepth` does nothing.
- Host, 29 Dec 2026: two new rows and one row used further, after the builder's half page. The default of `lobeBluntness` is pointed; presets with side lobes carry 1, and a tree saved before opens with 1 where it has side lobes.
- The first eight broadleaves of the series showed the fault: the fig's leaf was wrong.
- Host, 29 Dec 2026, on the two questions this spec opened with: the veins' angle follows from their count, and a full `lobeDepth` is today's fan, so the Japanese maple keeps its gaps with `lobeDepth` 1 where its sheet said 0.96.
- Host, 29 Dec 2026: a leaf with rays opens blunted 0. A leaf with rays and side lobes at once, of the shipped trees only the London plane, opens as near as the law comes, by one formula for all and none for the plane: 9 % smaller, its edge moved by 4 % of its length on average and 16 % at most. The shipped plane is fitted anew.
- Host, 29 Dec 2026: the hooks beside the gaps of plane and sycamore, and the step behind the redbud's last vein, are taken out in the law, not in the rows.
- Known gap: the blade has no notch where the stalk joins it. Redbud, katsura and lime have one.
- Built, 29 Dec 2026: of the 30 shipped leaves 28 bake the same bytes. The plane's is fitted anew. The Japanese maple's baked picture differs in one texel of 262,144, on the midline behind the point where its veins meet; its mesh and area are the same. Which vein is nearest is now asked by the true angle, behind that point too, without which a walk along `mainVeins` jumps.
- Built, 29 Dec 2026: a link and a tree kept in the browser state only what differs from their species, so the rule for saved trees is applied to them as well (`keptRays` in `apps/studio/trees.ts`). One that changes its lobes now always states its main veins, which is how a new one is told from an old.
- Built, 29 Dec 2026: 676 triangles for the plane's leaf before and after, and the same size of baked picture.
