---
id: old-trees-keep-some-dead-branches
title: Old trees keep some dead branches
---

## Goal

An old tree carries dead wood: bare, darker or bleached branches that stay in the crown for years before they fall. Today a limb is gone the moment it dies, so old trees look too tidy. About 25 of the 200 species of 1.0 show dead branches or tops in their photographs or pages, among them Scots and ponderosa pine, western red cedar, larch and the ghost gum.

Owner, 24 Dec 2026, on the ghost gum: "let's file an issue to have dead branches that would add a lot here. not needed for 1.0". Owner, 29 Dec 2026, shown the count of about 25 species: "Yes, build it for 1.0".

## Acceptance Criteria

- **R1** First a survey on paper, with sources: how long dead branches of different thickness stay on different species, and what they look like (bark lost, colour, broken ends, fine twigs gone first).
- **R2** A branch that dies may stay as dead wood for a time by the species' own propensity, thinner wood falling sooner than thick. At zero nothing changes, to the byte.
- **R3** Dead wood bears no leaves, flowers or new growth, loses its fine twigs first, and has its own look by degree: colour, lost bark, broken ends.
- **R4** Which branches die comes from the tree's own growth (shade, lean years), never from a random pick or a count.
- **R5** Dead wood takes no light from the living crown's account beyond the shade it really casts, and pays and draws no sap. Its cost in memory and time is measured on an old tree.
- **R6** Studio, three.js, Unreal and exported models show it; cutting and pushing work on it; wind does not move it like living twigs.
- **R7** Year by year, a dead limb wears away by degree; nothing appears or jumps between two years or two neighbouring points.
- **R8** Pictures beside photographs: the ghost gum, an old Scots pine, a larch and a western red cedar, judged by the host, shown to the owner.

## Boundaries

- No whole dead trees, no fallen wood on the ground.
- No dead side of a trunk and no hollow trunk (bristlecone pine, olive): another cause, not planned here.
- Which limbs are given up does not change. That a limb dies back over years is `a-limb-given-up-dies-back-over-years`; it is joined to this only if the paper shows that one law serves both.
- No species branch.

## Decision Context

- Read in the code on 29 Dec 2026, not run: a limb in debt for two years dies (`pipeline/grow/pass2.rs`) and is then taken out of the tree (`compact_dead`, `pipeline/grow/engine.rs`). `Tree::dead` already carries dead fronds and loose roots into the surface.
- One source so far, abstract only: dead branches still attached to old Douglas firs lose 4.34 % of their mass a year (Ishii and Kadotani 2006).
- The paper (R1) is `.flow/evidence/old-trees-keep-some-dead-branches/PAPER.md`; the host approved it on 29 Dec 2026 and decided:
  - **One row**, `/traits/form/deadWoodYearsPerCm`: the years a centimetre of dead wood's thickness stands. That the time goes with the thickness is our reasoning and no source's, and the code and the docs say so.
  - **It is a form row, fitted by eye** between about 2 and 8 with old Douglas fir as the anchor. The rule that a wood row moves only with a cited source is for the rows under `/traits/wood`; this row says what is seen.
  - **Dead limbs are held apart from the living tree**, in the frame of the limb that bears them, so the living tree is the same at every value.
  - **Dead tops stay out**, and so do trees whose crowns give nothing up: the leader never dies in today's grower. Which limbs die is not touched, and no value is fitted before the growth rules now being written for height and the leader's share are in.
  - **Four pull requests:** the limbs stand and fall; they look dead; they move as dead wood; the values and pictures of R8. A dead limb keeps the colour of living bark until the second. Seen on 29 Dec 2026 in our own renderer and in Unreal alike.
- Leaves and the thinnest twigs still go in the year a limb dies, all at once, as they did (R3's "fine twigs first" holds by thickness for all that is drawn as wood).

## Open Questions

- Does a limb that dies back over years follow from the same law? The paper found it does not: that is about which part of a limb dies, this about how long dead wood stands.
- What holds a dead branch's memory down on a tree of several hundred years? What has worn away is dropped every year. Measured in `MEASURED.md` beside the paper.
