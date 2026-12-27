---
id: the-package-traces-a-curve-without-drawing-tables
title: The package traces a curve without drawing tables
---

## Goal

The npm package grows a tree, its steps and its motion from the wood's curve, and hands out no curve. Still every build made the curve's clusters, which a renderer culls and simplifies by, and its fillets, which a renderer blends joints by. Whoever builds a forest or a moving tree in the browser waited for tables nobody reads. The audit of work nobody needs found it (branch `work-nobody-needs`, `AUDIT.md`, 4); the parent chat ordered it on 27 Dec 2026.

## Acceptance Criteria

- **R1:** A request says whether its curve carries clusters and fillets. Every caller but the package's module gets them as before, and what it gets is the same to the byte. The package's module does without.
- **R2:** Without the tables the tree, its wood, leaves, flowers, steps, twigs and motion are the same to the byte, and so is the wood's box, lobes and buttresses included.
- **R3:** Two smaller reads nobody uses go: the cover from overhead of a tree without leaves or flowers, which is made for the twigs, and the search along a run for where it thins when even its widest ring is thinner.
- **R4:** The gain is measured on forest models and moving trees. Work stops if less than 2 % of a forest model's instructions is left on average of a spruce, an oak and a beech of 30 years.

## Boundaries

- No parameter, no output and no public name of the npm package changes. `pipeline::Request` of the core crate gains one field, on by default.
- Thin wood in the forest's models (the audit's deletion 1) and the split of shader files are the owner's to decide and not part of this.

## Decision Context

- **One field, on by default,** `Request::curve_tables`. A renderer handed a curve without clusters draws nothing and reports nothing, so doing without them has to be asked for.
- **The box from the rings.** `Curve::bounds` joined its clusters' boxes. Where there are none it now joins the same box of each ring, through the one function the clusters use too. Working it out once and handing it to the steps and the twigs saved 0.1 to 0.2 % more and needed a type of its own, so it was left out.
- **The audit's figures were too good.** It named 5.6, 4.1 and 2.7 % for a forest model. Its throwaway build had a slightly larger box, which changed what the steps were solved on. With the box right it is 3.4, 2.9 and 1.4 %, R3 included. The average, 2.6 %, is above R4's stop; the beech alone is not.
- Figures: `.flow/evidence/the-package-traces-a-curve-without-drawing-tables/RESULT.md`.

## Open Questions

None.
