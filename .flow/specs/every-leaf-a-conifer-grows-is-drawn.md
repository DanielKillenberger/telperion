---
id: every-leaf-a-conifer-grows-is-drawn
title: Every leaf a conifer grows is drawn
after: [a-norway-spruce-is-as-full-as-a-healthy-one-in-the-open]
---

## Goal

The needles a conifer grows are the needles one sees. Today part of them is left out without a word: the grower counts them, shades the crown with them and pays for them, and the picture lacks them.

## What is known

Measured by the builder of `a-norway-spruce-is-as-full-as-a-healthy-one-in-the-open` on 26 Dec 2026, four seeds, base `885b5089d`:

| Leaf not drawn | 12 years | 30 years | 60 years |
|---|---|---|---|
| Scots pine | 66 to 73 % | 65 to 68 % | 52 to 64 % |
| Norway spruce, as shipped in 0.6.1 | 0 to 12 % | 11 to 39 % | 0 to 14 % |

- The packer seats leaf as needle shoots of a length that `twigReachM` sets, and a shoot goes only where a twig is long enough (`allocate_conifer_spans`). What finds no twig is dropped and nothing reports it.
- A smaller `twigReachM` makes the shoots shorter, and the spruce's leaf then fits.
- Unknown: how much other conifers of the library lose, and whether broadleaves lose any.
- `docs/principles.md`: what the pipeline cannot draw fails with an error, it does not take a silent way out.

## Acceptance Criteria

- **R1:** The share not drawn is measured for every shipped species and every library conifer at three ages and written into the evidence before anything is changed.
- **R2:** Each tree draws at least 98 % of the leaf area it carries, at every age from 5 to 100 years, by one rule that works by degree for every species.
- **R3:** A kept test holds R2 on the shipped species. It fails on the base.
- **R4:** The Scots pine will carry far more needles in the picture. Its form, canopy and leaf rows are fitted again beside photographs, so that the crown is not a solid ball; its physiology rows move only with a cited source.
- **R5:** Triangles of each step, memory and build time before and after. More than a quarter more triangles in the steps goes to the host with the choice.
- **R6:** The owner sees the pine, and every library conifer that changes by more than 10 %, before and after beside photographs, before it is merged.

## Boundaries

- No cap and no scaling of the needles to hide the difference.
- No species branch.

## Decision Context

- 26 Dec 2026, host: its own piece of work, because it changes the look of an accepted pine. The spruce is tuned first and fits its leaf without this change.

- 28 Dec 2026, measured: the grower read a leaf's area from its mesh, which made a pine's needle count for less than half. With the area read from the outline (`a-leaf-s-area-comes-from-its-outline-not-from-its-mesh`) the pine draws 73 to 87 % of its leaf on the base, not 33 to 40 %. The other losses stand: dawn redwood 8 to 15 %, Japanese larch 13 to 22 %, weeping willow 52 to 70 %. Both changes land as one pull request (host).
- 28 Dec 2026, host: leaf stays on the limb that grew it. No leaf moves to another limb to find room.
- 28 Dec 2026, host: four rows leave leaf out on purpose and stay as they are: `apicalTuft`, `cauline`, `basalShedding`, and short twigs, which have room for less than a whole shoot. R2 counts what is left after them.
- 28 Dec 2026, host: every living twig bears a needle shoot before any bears two, and shoots on one stretch of twig are turned about it.
- 28 Dec 2026, host: on a limb with less leaf than twig the shoots shrink, down to 0.7 of their length, along the whole twig, for every species. A starved limb does make shorter shoots.
- 28 Dec 2026, host: a needle's width and the canopy rows of the spruce and the pine may move to keep their look; no physiology row does. Both have needles 1.5 mm wide now, as real ones are 1 to 2 mm, and the spruce's `forwardLean` is 0.5.
- 28 Dec 2026, review round 1: no shoot grows past its species' own size to make up for another. A limb takes more shoots until its leaf is drawn, which costs 3 to 15 % more of them than letting them grow by a quarter did.
- 28 Dec 2026: a "length of living twig" is the wood between two nodes, not the twig from fork to tip. What the rule avoids is bare wood, and that is the same on either.
- 28 Dec 2026: the smaller blades of `axillaryFlush` (European beech) stand beside the leaf the grower counts and are not counted by it, as before. The measure leaves them out and says so.
- 28 Dec 2026, host judges R6 from the pictures; the owner need not be waited for.

## Results

`.flow/evidence/every-leaf-a-conifer-grows-is-drawn/RESULT.md`: every tree draws 99.9 to 100.5 % of its leaf.

## Open Questions

- The grower still shades and pays for the leaf that `apicalTuft`, `cauline`, `basalShedding` and short twigs leave out. Whether it should is a change to the growth law, not to the drawing, and is left open here.
- Leaves that one very short twig bears share its point, and they were already on the base: 9,151 of the 23,545 leaves of a weeping willow at 15 years. All the leaf grown there is drawn now, so 22,711 of 43,200 do. Shoots crowded by the hundred on a twig a twentieth of their length can also round to one packed direction. This gets a spec of its own (host).
- A crown that also stands fronds places each needle alone: a spruce of 25 years a millionth of the way to a date palm has 5.1 million placements for 76,000. The leaf is right, the cost is not (RESULT.md, "A first step out of a species").
- A leaf of 1.999999 leaflets has one, because the fraction is dropped. The same leaf then stands on more shoots.
