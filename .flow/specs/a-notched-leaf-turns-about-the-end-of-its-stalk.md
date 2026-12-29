---
id: a-notched-leaf-turns-about-the-end-of-its-stalk
title: A notched leaf turns about the end of its stalk
after: [leaves-can-have-a-heart-shaped-base]
---

## Goal

A leaf with a heart-shaped base stays on its stalk when it is drawn. The renderer tilted and stretched every leaf about the lowest place of its blade. That was the stalk's end until a blade could grow back past it (`cordation`). With a deep notch the blade turned about the bottom of its lobes, and the notch slid off the stalk.

Who asked: the host, 29 Dec 2026, from the builder's finding on the heart-shaped base.

## Background, seen on 29 Dec 2026

- At `cordation` 0.3 the notch stood about a twentieth of the leaf's length beside the stalk. It was not visible up to 0.15 on the leaves drawn. Measured real leaves reach 0.17.
- The mesh itself was right.

## Acceptance Criteria

- **R1** At every value of `cordation` from 0 to 0.3 the top of the notch stays on the stalk's end, in the studio, in the forest, in shadows, in three.js and in Unreal, but for what the leaf's own stretch and curl move it (below; host, 29 Dec 2026). A test measures the distance.
- **R2** A leaf without a notch is drawn as before, to the byte where the test allows it.
- **R3** A picture at 0.3 before and after.

## Boundaries

- The leaf's outline and its row stay as they are.
- No shader and no Unreal material changes (host, 29 Dec 2026).

## Decision Context

- Before 1.0 (host, 29 Dec 2026): people who explore the tree space can reach 0.3.
- **Built, 29 Dec 2026.** Every vertex of a leaf carries the place its blade turns about. That place is now the stalk's end, found by the function that ends the stalk's mesh (`stalk_end`). The studio, the forest and both shadow shaders read it, and so does Unreal's material. three.js does not turn single leaves, so there the mesh alone holds the notch.
- **What stays.** Each leaf is also stretched and curled a little by itself, measured from the blade's lowest place. That still moves the notch. On 4,096 leaves of 12 by 11 cm, drawn by the shader that shadows use, the notch stands this far from the stalk's end, in radii of the stalk (2 mm):

  | `cordation` | median | 95 % | farthest |
  |---|---|---|---|
  | 0.04 | 0.01 | 0.02 | 0.02 |
  | 0.12 | 0.09 | 0.14 | 0.19 |
  | 0.2 | 0.25 | 0.40 | 0.54 |
  | 0.3 | 0.58 | 0.91 | 1.23 |

  So at 0.3 the rarest leaves pass the stalk's radius. Before, 0.04 already gave 0.84, 1.59 and 2.41.
- **Culling.** The room kept about a leaf for its tilt needs no change: from the stalk's end the farthest place of a notched blade is nearer (0.087 to 0.108 m) than from the bottom of its lobes (0.122 m).
- **Unreal.** The data it receives is checked, not seen in Unreal.
- **R2.** Without a notch the place is the blade's lowest, as before, compared exactly on beech, spruce and Japanese maple.

**Known weak spots.**
- The place also seeds each leaf's random tilt, so a notched leaf tilts otherwise than before. No shipped tree has one.
- The lobes behind the stalk swing against the tip, as they should, and so can reach the twig.
- On a leaf part way to divided (`pinnaContinuation` between 0 and 1) with a notch, each small blade also turns about a place that share of its length up from its own base. Not measured.
- Joined leaflets: `.flow/specs/parked/joined-leaflets-stand-on-their-notch.md`.

## Open Questions

None.
