---
id: trunks-and-crowns-change-without-a-jump-as-you-walk
title: Trunks and crowns change without a jump as you walk
---

## Goal

A visitor who walks through the forest of 1,024 trees still sees trees change by themselves, after a near tree's detail was made to come in with the way (`a-near-tree-s-detail-comes-in-as-you-walk-to-it`). The owner: "it's the lod of the leaves... even more obvious when loading the scene and walking around". A measurement of every cause by itself named two worth a cure: a trunk that gets one more side, and the edge of the 16 slots that springs outward when a tree beside the picture leaves the view.

## Acceptance Criteria

- **R1:** As the eye comes nearer, no corner of a trunk or limb jumps. New ones come in where an old one is and slide to their place. The five one-picture jumps of the trunk are gone.
- **R2:** When a tree leaves the view, the other trees' detail hardly changes. In the 53 places fewer patches change by more than 3 of 255 in a quarter of a second than before; with every cause held still none does.
- **R3:** A tree that wants a slot is not kept waiting longer than before. One looked away from and back at has its detail at once if it is still on the card.
- **R4:** A crown's near page takes over from its far one only once every group in the crown has split. The three jumps of the birch at place 55 are gone.
- **R5:** Frame time and the card's memory are no worse than before on a MacBook.
- **R6:** A film of the birch at place 47 and of the trunk at place 62, before and after, looked at.

## Boundaries

- The 16 slots, how leaf groups open and which leaf shapes are drawn are not touched.
- The other causes in the table stay as they are, see Open Questions.

## Decision Context

### What changes by itself, and why

The way of 33 m over the river in still air, 1,024 trees at 1280x720 on a MacBook, 110 places 0.3 m apart. The picture stands still at a place while the eye that detail goes by walks on to the next in 8 pictures, so every change is the detail's own. One cause at a time was held back. Counted are patches of 40 pixels among the trees. Read on fada5aa68, 30 Dec 2026.

| Cause | Patches that change by over 3 of 255 in a quarter of a second, 53 places | Jumps in one picture, 109 places |
|---|---|---|
| Slots: their edge, and the fade | 40 | 0 |
| Groups of leaves and twigs opening | 7 | 3, all in one birch at place 55 |
| Wood made anew | 4 | 7, five of them one trunk |
| Shapes of leaves | 1 | 1 |
| Near shadow | 1 | 0 |
| All | 53 | 11 |

- With nothing moving no patch changes. Three readings with everything moving gave 54, 47 and 53.
- The 53 places are those where something changed and every fourth of the rest, so 53 is no average of the way.
- An earlier count, 19 patches before and 17 after the fade, compared two versions with each other. None of the 17 was a change of detail: they are near leaves that pass in front of what lies behind.
- The edge is the distance of the first tree without a slot, among those in view that ask. At place 47 a tree 27 m off beside the picture leaves the view, the edge springs from 48.2 to 53.6 m, and a birch 37 m ahead gains a tenth of its detail in a quarter of a second. It is spread over all 8 pictures: a shimmer, not a snap.
- A ring had `round(2.6 √r)` sides. One more sets every corner at another angle, so a trunk's ribs and the light on them jump in one picture. With a fixed number of sides the five jumps were gone.

### The trunk's sides

- The sides a ring asks for are a real number, and it draws the next of 8, 16, 32. Every other corner is new; it starts on the one before it and slides to its place as the ring asks for more. No side is ever wider than if the number asked for were spread evenly, so nothing is drawn coarser than before.
- The bark's relief already doubled its corners, but all at once. It follows the same rule, and where it first stands on the mesh its corners come in while it is under a quarter of its height. All at once they moved a corner by 8 cm.
- A carved trunk's rings above its carving follow it too, those between a span's ends among them. Only a span the carving reaches takes the portrait's.
- A portrait's own rings keep their fixed numbers.

- Not built: a trunk that keeps one number of sides near by. It would need the most sides everywhere and cost more than doubling does. Not measured.

### The edge of the slots

- It moves inward as fast as before, 0.6 s, so no tree is drawn without a slot for longer. Outward it takes about 4 s.
- A tree that comes into view with its detail still on the card has all of it at once. Before, it came in anew over 0.6 s though nobody had seen it without. One whose detail reaches the card in that picture comes in as before, or it would hold its slot longer against a nearer tree.
- Tried instead: a tree that left the view keeps its claim for 4 s, so the edge does not spring. It only put the spring off: at place 61 seven patches changed at once. Up to place 83, where that walk ended, 24 patches changed against 19 with the slow edge and 46 before.

### The birch at place 55

A near tree's crown is drawn from two pages. Only the far one holds the widest groups of leaves, and the near one takes over once those have opened. That was judged by the depth of the tree's foot. Every group opens by its own depth, so behind the trunk they were half closed still and the crown jumped in one picture. It is judged at the crown's far side now, and as soon as the far page is no longer needed: when that was left at twice as open, the jumps only moved to other places, 34 of them.

One such change can still be seen, at place 35. On the far page a leaf leans with the limb that bears it, on the near page with its own twig, so the whole crown shifts a little. Tried against it: a crown sways by its limbs until its near page draws, and its twigs' own sway comes in after. It cost more than it saved, for that sway moves a crown by more pixels the nearer it is:

| All 109 places | Patches over 3 of 255 | Jumps |
|---|---|---|
| As built, the sway untouched | 23 | 4 |
| The own sway comes in within a second | 68 | 2 |
| It comes in over some 2.5 m of the way | 168 | 3 |
| It comes in until the crown is 2.2 times as open | 459 | 4 |

### Room for the wood

The first guess of the room a view's wood takes was made for rings of 24 sides. With 32 a tree felled close by lost its cut's face for one picture. The guess is for 32 now, and holds a cut's two faces.

### Results

The same way before and after, on a MacBook:

| | Before | After |
|---|---|---|
| Patches over 3 of 255 in a quarter of a second, the 53 places | 60 | 29 |
| The same, all 109 places | 66 | 42 |
| Patches over 4 | 10 | 2 |
| Jumps in one picture | 12 | 6 |

- With every cause held still nothing changes, before and after. After was walked before the first review.
- Many patches lie close to 3, so the count differs from walk to walk. The build before the first review gave 19, 23, 2 and 4. Both builds walked twice more at the nine places where they differed: 10 and 9 patches after the review, 6 and 11 before it, and the same mean change.
- The jumps of the trunk at places 62 and 64 and of the birch at 55 are gone. The six left are single patches at 35, 46, 63, 83, 84 and 91; 83 was there before.
- The film's two scenes, the picture held while the detail walks on at 1.2 m/s: among the trees 9 jumps before and none after.

Cost on the same MacBook, the landscape page beside master's, three walks a load, two loads of each in turn:

| | Master | This |
|---|---|---|
| Frame, mean | 51.4 to 51.6 ms | 51.4 to 51.7 ms |
| Triangles | 19.116 M | 19.115 M |
| Card's memory | 3,393 to 3,436 MB | 3,377 to 3,396 MB |

Before was walked and filmed on 96285831d, after on a005e8e60 with this change on top, which are six and four commits older than the base of this change, b03d27a5f. The walks, the cost, the tests and the page check have the fixes of the first review; the second's touches carved trunks alone and has the Linux tests; the films were made before them and not again.

## Open Questions

- **A crown's change of page, place 35.** One patch, 3.8 of 255. The cure would be a far page whose leaves know their twig; see "The birch at place 55". In wind the two lie further apart, and that was not measured.
- **Wood made anew, places 70 and 72.** The light on a trunk 24 m off jumped in one picture, and with the wood held still it did not. Suspected: the rings along a span, which still double all at once. Not proven. The last walk does not show it; why is unknown.
- **The near shadow, places 46, 63, 67, 91 and 108.** Flecks of light change on a limb, at 91 and 108 on near leaves. At 67 they are still when the shadow is held. The others look like it and were not traced.
- **One leaf, places 80, 83 and 84.** At 80 it changes whichever cause is held still. 83 and 84 were not traced.
- **The plants on the bank.** Reeds and leaves at the lower edge of the picture change in one picture too, by up to 10 of 255 before and 8.7 after. The counts above leave out everything below the trees. It is the near shadow: with it held 38 such patches at place 62 become none, and no other cause held changes their number. Held in parts, it is the number of leaves each far tree casts with, which follows its distance from the eye; the map's place and depth have no part in it. A spec of its own follows.
- Most of these lie between 2.6 and 3.4 of 255, and a jump is counted from 2.5 on: some cross that line in one run and not in another.
