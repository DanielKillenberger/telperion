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
- Host, 29 Dec 2026: a leaf with rays opens blunted 0. A leaf with rays and side lobes at once, of the shipped trees only the London plane, opens as near as the law comes, by one formula for all and none for the plane: 10 % smaller, its edge moved by 3 % of its length on average and 9 % at most, measured on the law as built. The shipped plane is fitted anew.
- Host, 29 Dec 2026: the hooks beside the gaps of plane and sycamore, and the step behind the redbud's last vein, are taken out in the law, not in the rows.
- Built, 29 Dec 2026: of the 30 shipped leaves 28 bake the same bytes. The plane's is fitted anew. The Japanese maple's baked picture differs in one texel of 262,144, on the midline behind the point where its veins meet; its mesh and area are the same. Which vein is nearest is now asked by the true angle, behind that point too, without which a walk along `mainVeins` jumps.
- Built, 29 Dec 2026: a link and a tree kept in the browser state only what differs from their species, so the rule for saved trees is applied to them as well (`keptRays` in `apps/studio/trees.ts`). One that changes its lobes now always states its main veins, which is how a new one is told from an old.
- Built, 29 Dec 2026: 676 triangles for the plane's leaf before and after, and the same size of baked picture.
- Built, 29 Dec 2026, after the host's look at the six leaves: teeth are counted from the middle of the gap, where a tooth ends, and a vein's own edge has none where the blade stands whole. Before, a tooth cut off in the gap stood there as a hook. `nothing_hooks_into_a_gap_or_behind_the_last_vein` fails on the law before.
- Host, 29 Dec 2026: the Japanese maple's one texel is accepted against R4. The lobes are accepted (R8): plane and sycamore in the engine's picture, near and whole, and six leaves beside their photographs.
- Host, 29 Dec 2026, on the first review: the one known difference for saved trees. As a leaf becomes a scale (`scaleAppress`) it loses its gaps, those between rays as well as those between lobes. A saved leaf with `palmate` 1, no side lobes, `scaleAppress` 0.5 and no teeth had its rays apart; now their depth is 0.5, the gaps fill and the point where the veins meet moves. None of the 34 presets, starts and family files has both rows above 0. Keeping the rays apart would need one more value through the materials' inputs, both forest wires, wasm and the browser, so it is declined.
- Built, 29 Dec 2026, after the first review: an old link is read beside the lobes its tree had then, a built-in's or a Library tree's, and always says how blunt the lobes end. A value that is missing or that its row never took stays and is refused by name, in Rust and in the browser.

## Known gaps

- The blade has no notch where the stalk joins it, and a small knob stands there. Redbud, katsura and lime have a notch.
- The outer veins stand at most about 81 degrees from the middle one, so a fig's and a sweetgum's hand is narrower than the real one.
- A red oak's end lobe is shaped like an onion: that is the side lobes' law, which only grew pointed here.
- Below a lobe's end, on the flank towards the stalk, the edge has no teeth.
- The pattern of the side veins near the stalk may change its frame when a new pair of main veins begins. The outline does not jump.
- A saved leaf half rays and half side lobes may open with up to about 30 % other area.
- A leaf with rays that the explorer makes anew looks other than it did.
- `leaf_area_m2` counts the leaf's mesh, not the outline cut from it, as before, so it says little of a lobed leaf.
- The rule for old leaves stands in Rust and in `apps/studio/trees.ts`; a test in `router.test.ts` holds the two together.
