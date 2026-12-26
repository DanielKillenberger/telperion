# Result: a cut limb ends clean

Measured 26 Dec 2026 against master `45efa0f9a`, which has #392 and #396, on the tree as it is drawn in the year of the cut.

![A birch limb cut off, before and after](cut-birch.jpg)

Silver birch, seed 5, 40 years, everything above 7.4 m cut off. The same limb from the same camera.

| What | Trees | Master | Now |
|---|---|---|---|
| Cuts with a side twig footed past the cut face | spruce 30 y, seeds 1 to 16, six cuts each | 9 of 96, up to 9.4 mm | 0 of 96 |
| Cut faces with wood standing more than half their radius in front of them | oak 40 y, seeds 1 to 24, six cuts each | 368 of 9,989 | 44 of 11,255 |
| Limbs without a leaf that draw a bare twig | cherry 26 y, oak 40 y, spruce 30 y, 24 seeds each, cut at 0.6 | 0 of 782 | 0 of 81 |
| Uncut trees that changed | all 12 presets, seeds 1 and 42, `artifact_digest` | | 0 of 24 |

## Fault 1: wood past the face

It is still there after #392. It has one cause and two forms.

A twig stands on the nearest joint of its limb. A cut limb's last joint is the face, so every twig near the end stood on the face itself. A twig that leans back had its foot, which is sunk half the limb's radius into the wood, come out through the face: these are the 9 of 96. A twig that leans forward grew straight out of the sawn wood, as in the picture. The first report did not have this second form, because it measured against the cut's plane and not against the face.

Now a cut limb has one more joint, two of its radii behind the face, and no twig stands nearer. A side limb of the tree's own can stand nearer; its foot is sunk no farther than the wood goes.

## Fault 2: a bare stub

The drawn tree never had it, on master either. The check that found it read the cut's record of where a twig ends. A limb that lost all its leaves lays no twigs at all, so nothing is drawn from that record, in the year of the cut or the next. The check now reads the drawn tree. It also holds that a twig left without a leaf ends inside its limb's wood: the farthest reaches 2.02 of the limb's drawn radii from its middle.

## What else moves on a cut tree

Fewer limbs lose all their leaves (782 to 81 above), since their twigs no longer stand on the face where the cut took them whole. Sums over 24 seeds of each species, cut at 0.6 of the height:

| | Leaf drawn | Leaf drawn ten years on | Height ten years on | Carbon removed |
|---|---|---|---|---|
| Cherry | +0.9 % | +0.3 % | 5.44 m, the same | -0.7 % |
| Oak | +1.1 % | +0.2 % | 8.87 to 8.86 m | -0.1 % |
| Spruce | 0.0 % | 0.0 % | 9.87 m, the same | 0.0 % |

One figure is worse. A limb left with one short leafy stub keeps a whole shoot, whose leaves do not all fit the stub. There are more such limbs now, so in the year of the cut a cherry can be drawn with up to 18 % less leaf than it grew (seed 4; 5 % on master). Ten years on it is under 1 %. The test's bar did not move.

## What is left

- 44 of 11,255 oak faces: side limbs that grew just below the cut, and forks a millimetre or two below the end of a cut twig.
- One spruce cut of 144 (seed 6 at 0.6) has a foot 7 mm past the cut's plane. It stands on an uncut limb that all but touches the plane, and is hidden in that limb's wood.
- The face still has bark on it and is shaded as a dome. That is the next spec's, `a-cut-face-shows-the-rings-of-the-years-the-tree-grew`.
