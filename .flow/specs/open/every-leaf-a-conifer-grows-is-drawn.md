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

## Open Questions

None before R6.
