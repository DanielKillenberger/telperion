---
id: forest-averages-from-the-growth-law
title: Forest averages from the growth law
---

# Forest averages from the growth law

## Goal

A distant forest is worked out by the same growth law as a near tree, at a coarser resolution. No stand-in trees, no fitted crown shapes. Owner, 22 Dec 2026: "i really want to avoid standins. Our principles should make this clear. There must be a way to derive higher level averages from a procedurally generated set of trees somehow?"

This replaces steps 5 and 6 of the shape in `forested-planet-prototype-on-mote`, and its idea of a function fitted to grown trees.

## What the grower does already (host, read in the code 22 Dec 2026)

- Limbs are `Segment`s. The leafy shoots on them are not built: a `Cohort` (`crates/telperion-core/src/pipeline/grow/arena.rs`) carries their count, leaf area and wood by birth year, and the yearly law moves those numbers. A twig is built from its key when a view needs it (`twigs.rs`).
- The light they share is a lattice of 0.5 m cells (`light.rs`, `CELL`). AGENTS.md allows counting because shoots that cannot leave a cell of the tree's light may be carried as counts moved by the same law: "that is the growth".
- `CrownSummary` and `ExternalCanopy` already let a neighbour's crown shade a tree as a sum.

So growth already has an average below 0.5 m. This spec asks whether that boundary can move up.

## Design (host, not tried)

1. **The counting size follows the view.** At 0.5 m only shoots are counted. At 1 to 4 m whole boughs are counted, by order, age and vigour. Above the size of a crown, whole trees are counted, by species, age and height.
2. **One law.** Light, carbon, bud release, extension and shedding are the grower's own rules, applied to counts. No second generator and no table fitted to its results.
3. **Counts by class, not one mean.** The law is not linear: ten trees in mean light do not grow as ten trees in ten different lights. So a cell holds a spread of classes. Forest science does the same: the Ecosystem Demography model (Moorcroft, Hurtt and Pacala, 2001) derives the average of an individual-based forest model from size and age classes. To be read before use.
4. **The seeds stay under it.** A tree's place, species, age and its draws before growth are known without growing it, so a cell counts its own trees, not typical ones. What growth draws later enters as an expected value and a spread.
5. **Coming closer** lowers the counting size and the same trees are resolved further. The coarse value is the expectation of the fine one, so the step shrinks as more trees share a cell. How large it is for one to three trees a pixel is the main risk.
6. **The look** comes from the additive sums proved in R1 on `prototype/forest-sums`.

## Acceptance Criteria

- **R1** With today's counting size nothing changes, byte for byte.
- **R2** One tree at counting sizes 1, 2 and 4 m, against its own full growth, for the 800 trees of the prototype at ages 25 and 50: height, crown width, leaf area, and leaf area per cell. Error and growth time are given for each size.
- **R3** A hectare grown as counted trees, against the sum of 400 trees grown in full: leaf and wood area per height layer, cover and brightness in the R1 views. Mean and spread are both compared.
- **R4** The cost of one hectare at each counting size, and from it a stated estimate for a 10 km circle, about 12.6 million trees.
- **R5** A verdict: which counting size serves which distance, what fails, and whether the visible step on coming closer is under a pixel and 5 % in brightness.

## Boundaries

- A prototype on a branch, processor only. No library default changes.
- No fitted surrogate, no library of example crowns, no billboard. If a rule cannot be moved to counts, name it and stop, rather than fit it.
- Neighbours that shade each other are in scope only as far as `ExternalCanopy` carries them today.

## Decision Context

- Owner, 22 Dec 2026: no stand-ins.
- The six seed draws of the prototype's R2 are the grower's own inputs and stay useful. The linear fit on them was a surrogate and is dropped.
- AGENTS.md, "Botanical growth is the product": no speed-up may replace growth with a shortcut beyond its measured tolerance; counting by the same law is not such a shortcut.

## Open Questions

- None. The owner settled the start on 22 Dec 2026 (below).

## Go-ahead

Owner, 22 Dec 2026: go ahead, before the film. The work runs on branch `prototype/growth-law-averages`, from `prototype/forest-sums` at 5cb422a82, on the processor only. No pull request and no merge.

## Results

22 Dec 2026, on the branch. `.flow/evidence/forest-averages-from-the-growth-law/SUMMARY.md` is the short version, `RESULT.md` beside it has every number.

- **R1** passes: byte-equal on 16 trees of 12 presets and on the hectare's 400 sums.
- **R2** measured on the 800 trees. Counting while the tree grows is wrong, or right and hardly faster. The rule that does not move to counts is a side bough's yearly extension, driven by the light at its own tip.
- **R3** measured. The best counted hectare holds 2.2 % less leaf and is up to 7.5 % darker. A tree grown in full and counted afterwards stays within 2.8 % in brightness.
- **R4** measured on 400 trees. Growing every tree in full once takes 51 minutes for a 1 km circle and 3.5 days for 10 km, on 32 threads.
- **R5** no counting size above 0.5 m serves growth at any distance from every angle.
- **Open for the owner:** may one grown tree stand for a class? Measured apart; the recommendation is no.
