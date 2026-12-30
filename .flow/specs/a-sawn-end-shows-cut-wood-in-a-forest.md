---
id: a-sawn-end-shows-cut-wood-in-a-forest
title: A sawn end shows cut wood in a forest
after: no-view-shows-the-inside-of-wood
---

## Goal

A stump or a limb that was sawn shows a face of cut wood in the forest's renderer too, on the plane the saw went along, and not bark drawn together to a point.

Who asked: the host, 30 Dec 2026, on seeing an oak's stump from above.

## Acceptance Criteria

- **R1** Every end a blade cut, 5 mm in radius and stouter, ends in a face of cut wood in the forest, on the saw's own plane however the limb leans. An end that wind broke, and any other stout end, keeps the point that closes it.
- **R2** Nothing shows between the bark and the face: the bark's last ring and the face have the same corners. Nothing stands through a face or shades it from past the saw: not the limb's own bark, nor the coarse wood and the gathered twigs that cast its shadow. Tests read the emitted vertices of a stump and of a leaning limb, the coarse tubes, and a gathered twig.
- **R3** Pictures of a stump from above and of a leaning limb, the Studio beside the forest.
- **R6** The face and its rim have the colours the Studio gives them, from the same function (`telperion_materials::cut::look`), with no new texture read.
- **R4** An uncut tree is drawn as before.
- **R5** From `no-view-shows-the-inside-of-wood`: the forest's test of a limb from outside asks that its thick end is seen.

## Boundaries

- The face is the one the forest draws on a tree it fells itself (`shade_cut_face`): round even rings, no strokes of the saw, no torn hinge and no cracks. The Studio's own face has all of these.
- Wood thinner than 5 mm in radius keeps the end it had.
- No new buffer, no new shader file and no new parameter row.

## Decision Context

- **One shader, not two** (host, 30 Dec 2026). A sawn end takes the face a felled tree has: `shade_cut_face`, and a fan across the limb's last ring. The span that used to close the end in a strip is now that face and nothing else.
- **The plane travels in the point past the end.** On a sawn end that point is never drawn, so the normal of its frame is free to be the saw's. Two bits of the span's flags that no packer set say which span is a face and which lie near one (`FLAG_SAWN`, `FLAG_BY_SAW`).
- **The limb's last ring slides along the limb onto the plane**, as a felled trunk's does, and all other bark stops 4 mm under it. The packer drops the points the ring may reach back over.
- **Limbs that share a cut lie at slightly different depths**: the face of a thin limb is up to 4 mm under the saw's plane, a stout one's a millimetre, so the stouter hides the thinner where they meet and neither flickers. The Studio cuts one by the other instead.
- **Sawn limbs are no shoots**: the emitter of smooth shoots has another ring at its end than the face.
- **The rim** (host, 30 Dec 2026, on the first pictures: a pale grey band that reads as plastic). A species' row in the forest's table carries the first three rows of `cut::look`: sapwood, heartwood, bast with the bark's share of the radius. That is 48 bytes a material and no buffer. The bark cut through goes from the bast's brown to black, as the Studio's does: `wood.wgsl` keeps the weathered colour for the bark seen from outside. The first try used that colour and gave a grey band again. The dark deepens over all the bark's width, where `timber.wgsl` reaches it at half: in the Studio the bark's ridges carry it to the edge, and this face has none. A tree the forest fells itself takes the same colours; until now they were two fixed ones for every species.
- **A sawn end marks its own corners.** Bark held on the mesh is not enough to know them by: coarse wood and a felled tree hold theirs too, and lost a carving's relief for it (review, round 1). One value of the seven bits, 126 of 127, now says it.
- **What lies near a saw is told by its place**, not by its distance along the limb: a limb can creep back under the plane (review, round 1).
- **The search for a limb's saw stops at the limb's end** (review, rounds 2 and 3), so a wrong mark in a packed tree never puts a limb on another's saw. The host preferred a check as the tree is read. Near detail streams to the card unread, so its reader sees no limbs and that check would leave one of two ways open. The search runs once a marked span, not once a vertex, and costs one comparison more a step; an uncut tree has no marked span.
- **Shadow.** The first pictures had a dark band across the stump. The coarse wood that casts far shadows ended square to the trunk, so its high edge stood over the face. Coarse tubes now end on the saw's plane too, in the forest and in the steps other engines get. The gathered twigs in that wood are wider than the twigs they stand for, and are held under the plane.

## Outcome

Delivered by #605 (`a005e8e60`), which carried #596. It was left in `open/` there and is closed with the text of 0.8.0 (#608).
