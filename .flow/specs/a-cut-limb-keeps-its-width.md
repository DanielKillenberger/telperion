---
id: a-cut-limb-keeps-its-width
title: "A cut limb keeps its width"
after: [a-trunk-s-bark-never-folds-over-itself-at-a-bend]
---

# A cut limb keeps its width

## Goal

A tree is cut in two ways. At once, the drawn tree is parted where the saw goes. A moment later the tree that stands is built again without what fell, and grows on from there. The two did not agree: the rebuilt stump and stubs were thinner than what the saw had shown, by up to 37 % on a forked oak, and could stand a decimetre to the side. A game that swaps one for the other shows the wood shrink and jump.

After this, a cut limb ends as wide and where it was when the saw met it, and it grows on from there.

## Acceptance Criteria

- **R1** A tree never cut is identical to the bit.
- **R2** The tree is parted and built again, with wood as stiff and light as it may be. Every trunk and every stem thicker than 5 cm ends within 2 % of the width it was drawn with; every other limb within 5 %. Birch, pine and oak, an oak with several stout stems, a tree that stores water. What stays outside is named with its cause.
- **R3** The middle of the stoutest cut ends stands within 5 % of their radius of where the whole tree was drawn there. Cases, from the change before this one: Telperion seed 7 at 12.1 m, the made English oak's seeds 4 and 5, Laurelin's, the Oregon oak's and the Scots pine's seed 3.
- **R4** The same cut twice changes nothing. A cut played again gives the same faces to the bit, and a cut tree that is saved and opened keeps them.
- **R5** In the years after the cut the limb grows on from that width, without a jump, for three years.
- **R6** Reading how the tree was drawn takes at most 10 ms on an oak of 60 years.

## Boundaries

- The grower does not learn how the surface is drawn. The session, which holds both, asks the surface's own function.
- No row, no species branch.
- What the Unreal plugin draws of it is checked with the plugin's own change.

## Decision Context

- Host, 28 Dec 2026: a cut end is drawn on the line the whole tree had there, and a cut stub goes on leading its fork. The cut session reads it, not the grower. A face keeps two things: the drawn radius over the wood's own, and how far the drawn middle stands from the wood's. The bars above are the host's.
- Three causes, each found by a run:
  1. A segment cut short was squeezed: its whole taper went into what was left of it. It now keeps the taper it had (`Taper`).
  2. A sawn stub bears nothing, so the fork below it handed its lead to a side shoot, and the stub was drawn as a side limb. A sawn stub is no dead tip and keeps its lead.
  3. What thickens a limb and moves its middle (the swelling at a bend and at a fork, the spread of sharp bends) is read from the wood on both sides of a ring, and the cut takes one side. This is what the face now keeps (`Drawn`).
- Builder: the outline is read where the drawn limb enters the cut, by the rule that parts the standing tree (`Solid::entered`), not at the wood's own length along it. The two differ by up to 20 cm just over a fork, where a side limb's drawn piece starts inside its bearer.
- Builder: a freed limb springs up and may meet the saw again. That end too is read from the tree as it stood before the cut (`grow/whole.rs`), else it is read from a tree that has already lost the wood beyond.
- Builder: the rings before a cut end come along with it, over thrice the way it moved. With the last ring alone, 22 of 277 ends turned by more than 25° in their last piece and 4 ran backwards, stems over 10 cm thick among them; now 4 and none.
- Builder: a side limb near a cut is seated on the ring as it was moved. On six cut trees 2,426 side limbs all stand within their bearer.
- Builder: a cut with several sides gives a face the side the drawn limb goes in by, which just over a fork may be another than its wood's.
- Builder: all that can fail in a pass is done before any wood goes, so a cut refused halfway leaves the tree as it was.
- Builder: what a blade leaves stands as high off the saw's plane on every limb it went through (`Saw::rise`). Until now it lay as far along each limb, so on one that leaned it sank less, and stood up to 0.7 mm over its stem. With a limb's end at its true place, 2 cm further out, its bark then showed in the wood of a forty-year birch: 658 pixels, and 20 now, all of a drying crack. The thickest limb's face is the one it was. Splinters of a break still follow each limb's own grain.
- Builder: the test of R5 allowed a cut end to widen by a tenth in a year. With #501 a stub whose buds wake lays more: a sixth, on master alone too. The test now asks for the promise itself: an end widens by what its wood lays, no more and no less, within a twentieth of a millimetre. A cut piece comes down from the width of the wood it carries on to its own, so an end cut before it is there widens by both rings, each by its share. That is why one birch stub widened by 1.5 mm where its own rings laid 2.5, and why a shoot of 7 mm lost 0.46 mm when its fork's lead went to another.
- Owner, 28 Dec 2026, asked whether a topped spruce's woken shoots must stay under a tenth of its shoots only where a side branch leads: "Yes, only where a side branch leads". The number stays, and so does the limit of 2 trees in 36 without a leader. With this change joined to #501 the leaderless tree of seed 30 has 11.5 %, 9.7 before. Its cure is `a-cut-tree-always-hands-its-lead-on`.
- Tried and taken back: a cut end put on the straight line between two rings. The cause it was made for did not exist.

## Result

Trees of stiff wood, parted and built again, the base (27f1c9e20) against this change. "Off" counts stems over 5 cm thick that are more than 2 % from their drawn width.

| tree | cut at | stems | off before | worst before | off now | worst now | stoutest aside, before and now |
|---|---|---|---|---|---|---|---|
| Telperion, seed 7 | 12.1 m | 12 | 7 | 34 % | 0 | 0.1 % | 101 mm, 0 |
| made English oak, seed 4 | 1 m | 11 | 10 | 37 % | 0 | 0.0 % | 103 mm, 0 |
| the same | 3 m | 46 | 40 | 18 % | 0 | 0.3 % | 3 mm, 0 |
| the same, seed 5 | 3 m | 35 | 28 | 12 % | 0 | 0.3 % | 7 mm, 0 |
| Laurelin, seed 3 | 4 m | 2 | 2 | 13 % | 0 | 0.0 % | 4 mm, 0 |
| the same | 12 m | 20 | 11 | 15 % | 0 | 0.9 % | 0 mm, 0 |
| Oregon oak, seed 3, 40 years | 3 m | 8 | 6 | 13 % | 0 | 0.0 % | 0 mm, 0 |
| the same, 60 years | 4 m | 15 | 13 | 22 % | 0 | 1.1 % | 18 mm, 0 |
| the same, 60 years | 8 m | 17 | 16 | 16 % | 0 | 0.1 % | 11 mm, 0 |
| Scots pine, seed 3 | 4 m | 17 | 12 | 13 % | 0 | 0.1 % | 0 mm, 0 |
| silver birch, 20 years | 4 m | 1 | 0 | 0.9 % | 0 | 0.0 % | 0 mm, 0 |
| date palm | 4 m | 1 | 0 | 0.0 % | 0 | 0.0 % | 0 mm, 0 |

- **R1:** the digests of every artifact of eleven shipped species, two seeds each, are the same as the base's.
- **R6:** on the oak of 60 years the reading takes 1.4 to 2.6 ms over all passes, in three cuts of 47 to 182 ms. Telperion's takes 5 to 16 ms, in four cuts of 75 to 131. The made English oak, a hundred years old, takes 15 to 92 ms, in three cuts of 0.8 to 1.2 s. One run each, on a shared machine.

What still differs, by its cause:

- **A limb's foot stands out of a face as a knob.** A limb is drawn from some way inside its bearer. Cut close under it, it falls whole, and its foot sticks out of the fallen piece's face. The gap is older than this change. The host took its mend out of here on 28 Dec 2026; it has its own spec, `a-sawn-limb-s-foot-is-cut-and-closed-as-a-solid`.
- **Sawn twigs have no face on the rebuilt tree.** Twigs up to about 7 mm are ended by the crown's own trim, which gives none; the parted tree shows about 35 on a birch of 20 years cut at half its height. All faces together are 195 cm² parted and 189 rebuilt, 3 % apart; with stiff wood 215 and 206, 4 %.
- **The rebuilt tree has more leaves.** The same birch keeps 19,113 parted and 20,175 rebuilt, 5.6 % more. This has its own spec, `a-cut-tree-saved-and-grown-again-has-the-leaves-it-had`.
- **A freed limb springs.** The parted tree does not move and the rebuilt one does. With wood half as stiff the thin limbs' steps to the side double and their widths stay, so it is the spring. Where a limb springs into the saw again it is cut a little lower.
- **A shoot under 5 cm that leaves its limb in the cut itself** has no wood of its own left. Its face is part of the limb's.
- **A limb that begins over the cut, inside the wood that bears it,** keeps a millimetre there in the parted tree, where nobody sees it.
- **A twig under 3 mm in radius** may spring further than its own width. In the cuts above five such twigs, all of 1.8 to 2.9 mm, are not found again where they were.
- **The same at twice the size:** of a spreading stool drawn at scale 2, two twigs of 5.7 and 6.1 mm are not found where they were.
- **A twig laid along its bearer** is no limb of the grower's. Its own rule ends it (`grow/trim.rs`), which this change leaves alone, and the rebuilt tree may not show the stub the parted one does.

A side shoot of one piece, cut past its middle, ends within 0.9 % of its width in 14 young cherry shoots. The first reading of the wood's own radius made them 17 to 29 % too wide; the review found it.
