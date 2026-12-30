---
id: twigs-differ-in-strength-and-show-their-joints
title: Twigs differ in strength and show their joints
---

## Goal

A branch carries a few strong shoots and many short weak ones, and each shows the joints its leaves and buds sit on. Today twigs look like wires. The owner, 29 Dec 2026, on the creek forest: "also twigs i don't know they look like wires. Not natural", "too monotone in size?"

## Acceptance Criteria

- **R1:** On one branch, shoots differ in strength: a strong shoot is longer and thicker together, a weak one shorter and thinner together. The spread of lengths and of base widths on a silver birch, a beech and an oak lies within what a cited source or a measured photograph gives.
- **R2:** Strength follows from causes the tree already has (the light a shoot stands in, its place along its bearer, the wood that feeds it) and its own keyed draw, by degree. No list of sizes, no species branch.
- **R3:** The ends of twigs are not all of one width. (The joints seen close moved to `a-twig-s-leaves-stand-at-its-joints-and-the-joints-show`, host, 29 Dec 2026.)
- **R4:** The tree keeps its leaf area, and its height and crown width stay within the ordinary difference between seeds; leaves stay on their twigs.
- **R5:** Wood on the card and the tree's memory grow by at most 5 %, the time to grow and mesh by at most 5 %, and nothing changes at the far steps but the tree's own new shape.
- **R6:** Close pictures of a birch, a beech and an oak twig in leaf and bare, before and after, stand beside photographs. Whether they still read as wires is judged after the joints.

## Boundaries

- Colour and light of twigs and leaves belong to the follow-up of the forest scene, not here.
- The number of shoots a limb bears stays; forks follow the shoot's own joints.
- Published trees are never rewritten.

## Decision Context

Read in the code on 29 Dec 2026 (`crates/telperion-core/src/pipeline/grow/twigs.rs`, host):

- A shoot's length is the species' reach times (0.55 + 0.65 of a uniform draw), so nearly all shoots of a branch are alike in length; no long tail.
- Its base radius is held between 1.0 and 3.8 mm, or what its length needs to stand; it follows from the length alone, with no strength of its own.
- It thins by one smooth law (half after 0.45 m, a little at each fork) down to one floor per bearer, so all ends are one width.
- Nothing swells at a node.

Whether the drawing keeps a swelling of a millimetre at the usual close view is unknown until tried.

Shipped trees may change where they look as good or better (owner, 2026-09-20 and 27 Dec 2026).

Decided on the trial's pictures (host, 29 Dec 2026):

- The strength law stays, for every tree. It alone does not take the wire look away.
- No swelling of the wood's own radius; `twigs_taper_from_their_bearer_to_a_living_tip` stays word for word. Joints belong in the drawn surface, at the places where a shoot bears its leaves.
- Strength makes no tree taller: the mean over a tree's leading shoots stays what it was, by one law for all trees.
- Two pull requests: this one is the strength law, the joints and the leaves' move to them follow in `a-twig-s-leaves-stand-at-its-joints-and-the-joints-show`.

- One mean length for every shoot and one share for every fork; what holds a tree's height is how far a shoot rises half way along, for a tall shoot of a crape myrtle leaves its branch leaning and then turns up. No shoot ends finer than its species' own, a strong one ends stouter (host, 29 Dec 2026).
- A shoot that stands out beyond the crown leads too, as far as its outer half stands out beyond the limbs. The cause: a shoot that stands free gets the light. Without it a few long side shoots carried a young spruce's crown out by 26 to 36 % and a young birch's by up to 18 %. As built, over 12 seeds, height and width against before: spruce of 6 years -1.4 and +5.8 %, birch of 4 +0.5 and +3.5 %, birch of 8 +2.3 and +0.3 %, beech of 6 -1.5 and +1.2 %, pine of 6 +0.6 and -0.5 % (host, 29 Dec 2026).
- Tried first and left: that a shoot leads the more the nearer it stands to its limb's end. The young spruce stayed 28 % wider and the birch's branches lost much of their variety (0.38 for 0.50 in the spread of shoots on one limb), because the shoots that make a sapling wide stand all along its thin limbs and not at their ends.
- The light a shoot grows into moves its odds by a fifth. A larger share lifts the mean with the odds, for shoots grow into more light than their branch has, and gave the weeping willow 4 to 5 % more wood.
- The control beech's bow is asked of twelve trees. The owner, 29 Dec 2026: "Yes, 12 trees with at least 0.037 each". The mean was 0.0396 before and 0.0384 when asked; as built it is 0.0387.
- Eight tests asked one tree, a few, or the longest twig of each, and turned red. Seven ask many trees now or a twig of like reach; the maple's sun and shade leaves are compared with the same crown without light, because a short twig in the shade holds a smaller spray. Each new form was run on the base too and passes there; the pull request has both results. Nothing in the generator was fitted to them but the light's share, which keeps the control willow under its cap of wood.
- A longer shoot has more joints, and joints bear forks. A rule that held the number of forks would be an outcome set by hand. The shoots off limbs stay the same in number (seeds 1 and 2 of seven trees: the same on thirteen, 3 fewer of 10,084 on one maple). Their forks, seed 1 and seed 2: birch 5372 to 5602 and 4136 to 4281, beech 8269 to 8226 and 8441 to 8541, oak 1855 to 1858 and 1900 to 1944, maple 7577 to 7152 and 6322 to 6022, pine 4379 to 5116 and 3391 to 4217, spruce 28630 to 27281 and 26852 to 25316; the willow bears none. Boundary reworded to say so (host, 29 Dec 2026).
- What the new trees brought to light, and what was mended for it, no bar moved (host, 29 Dec 2026):
  - A twig whose foot was drawn half a millimetre inside a cut was taken by the cut on screen and kept by the tree grown again. A twig that leaves the cut within its own foot's width stays now, in both; what stands on no other limb, a trunk or a cane on ground of its own, still goes with its foot. Of 96 birches 84 keep to the bar, where 79 did before this spec.
  - A far picture spent an eighth more leaf groups on the willow, nearly all with less leaf than one pixel. Such a group joins the nearest.
  - Line of sight took leaves as spread evenly in each cell of its grid. It counts eight parts of a cell now.
  - The test of glimpses through a crown read its 4000 leaves in runs, a few whole twigs. It reads the same number spread over the tree.
  - The pine's steps in the sun are asked of 24 trees and 15 must keep, the same share as 5 of 8, with the worst bar as it was. 16 do. Of 96 pines 68 kept it before and 69 do now: a pine's steps are 8 % too bright with the sun behind the viewer, before this change as after it. So this change moves nothing there: one tree more keeps the bar of 96, and a pine's own difference is -0.02 points, give or take 0.33. At that share any 24 pines fall under 15 about one time in six, so a later change of growth may miss the bar by chance: ask 96 before looking for a cause (host, 29 Dec 2026: the bar stays).
- A far tree's leaf groups are sized height by height, and a near crown fills up so that their width changes evenly. Two drawing tests asked for it: an Italian cypress at 80 m, which was a third too narrow at its middle on master too, and a birch one walks up to. That second test moved a tree's detail alone; it moves its crown with it now, as the renderer does, and its limit at arrival fell from 0.25 to 0.03, its others as they were (host, 30 Dec 2026).
- Known fault, on master before this: a tree on its way in that is grown again has all its detail at once, up to a quarter of the picture and for a birch of 6 years two fifths, and one that leaves the near tier while its detail is in loses its fullness at once, up to a fifth (birch of 15 years, measured 30 Dec 2026).
- Known fault: a twig brushed by hand stretches with its reach. The solver bends each straight line out from a limb and keeps its length; a side twig that stands across such a line is carried by several, each turned by its own amount, and is drawn out between them. The longest twigs stand 15 % further out now, so theirs rose from 4.1 to 5.3 % over 192 oaks; up to a metre out nothing changed (4.5 %, now 3.9 %). It is how the solver sees a twig and no slip of a line, so it is not mended here (host, 29 Dec 2026).
- Known fault, on master before this: an oak (seed 14, 30 years, cut at 0.35 of its height) loses the face of a stub 28 mm long when the cut tree is grown again. Here none of 288 cuts lost a stub.

Sources: Suzuki 2003, Annals of Botany 92:339 (shoot lengths of a Japanese oak and of birches); Miyata and others 2011, Annals of Botany 108:1279 (width against length). No measured spread was found for the silver birch or the European beech themselves, so R1 is met in kind: skewed, and long with thick.
