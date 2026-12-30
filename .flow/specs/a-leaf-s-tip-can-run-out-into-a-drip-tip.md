---
id: a-leaf-s-tip-can-run-out-into-a-drip-tip
title: "A leaf's tip can run out into a drip tip"
---

## Goal

A leaf's tip can run out into a narrow point, as on a small-leaved lime, a fig of the rain forest or a katsura. Today no row asks for it. The shipped lime shows a small one only by accident: its very shallow teeth switch the cut edge on half way.

Who asked: the host, 29 Dec 2026, from the builder's finding on the heart-shaped base.

## Acceptance Criteria

- **R1** One row sets how long the tip runs out, by degree, 0 by default. Every shipped leaf stays as it is at 0.
- **R2** The lime with a notch and a drip tip is shown beside its photograph.
- **R3** No more triangles for a leaf that does not use it.

## Boundaries

- One row, at most (host, 29 Dec 2026). No shipped tree is given it here: the lime, birch and fig below are values for pictures.

## Decision Context

**The three botanical questions.**
- *A cause, not an outcome.* A drip tip is what the blade's tip adds by growing on after the blade beside it has stopped. The row says how much of the blade's length that is.
- *No existing row gives it.* `tipSharpness` already goes to 8, and narrows the whole upper half: a broad blade with a narrow tail is not among its shapes, and there is no restriction to relax. The small tip on the shipped lime is the cut edge switched on half way by its shallow teeth.
- *Seeds still differ* through the size and pose each leaf has. The row is a trait of the species, and counts nothing.

**Built, 29 Dec 2026.** `/element/acumination`, wire 535: the share of the blade's length the tip runs out over, 0 to 0.35, 0 by default. Not for a card, a needle or a palmate leaf. The law is in `margin.rs` and, the same, in `leaf_bake.wgsl`, where it takes the one number of the leaf's uniform that was free. The teeth end before the tip.

- **R1** At 0 the outline is the old one at each of 3,000,000 places of random leaves. The row's tests ask for a tip that is narrow, no jump along the row, a mesh that has the area the leaf is counted for, and a device that draws what the CPU says.
- **R2** Lime at 0.17 (with `cordation` 0.1), silver birch at 0.16 and sacred fig at 0.30, beside a herbarium sheet (Tilia cordata, Wikimedia Commons, 2020), an iNaturalist photograph (Patrick Hacker, CC BY) and Wikimedia Commons photographs (Kenraiz, CC BY-SA; Pimpinellus). Each was looked at alone, at every level, and on a shoot from 0.8, 2.5, 6 and 15 m. The tip stays at every level.
- **R3** The finest level has as many triangles with the tip as without: 316 for the lime and the fig, 52 for the birch. The coarser levels are chosen by their error and move a little either way: the lime has one level more, the birch one less.

**How many of the 200 need it.** Their local files hold parameters and no word on tips, so this is an estimate from the names, not a count: about 30 with a whole blade, among them the birches, the lime, the elms, the cherries, the poplars, the hazel, the dogwoods, coffee, cacao and the sacred fig.

**Review of #572, round 1**, all three real, each with a test that failed first.
- S1: the area of a partly rounded blade was counted with a longer tip than its mesh has, 5.8 % off at the most tried. It is laid flat with the tip and the notch its roundness leaves it: 0.4 % at the most.
- S2: a tip under about 6e-8 divided nothing by nothing at the blade's end. Under 1e-6 there is none, in both copies.
- S3: a blade that closes very sharply swelled again before its tip. The tip now adds to the square of the width what the blade leaves of it, so it can only fall towards the point, and no more than a fifth of the width.

**Known weak spots.**
- A palmate leaf gets no tip on its lobes, as a sugar maple has. The row does nothing there.
- Where lobes are round (`lobeBluntness` 1), the lobes hide the tip, and on a blade cut into joined leaflets it fades with the other cuts.
- A leaf of ten sections, as the birch's, loses about 3 % of its width at the shoulder above 0.3.
- The tail's width has no row. The fig's is a little thicker than the photograph's, and the lime's tip shorter than the sheet's.
- The tip is part of the blade's length, so a leaf given the row has less area at the same length, and its tree changes with it. A species fits `length` with it.
- The forest's packets carry one number more, so both their versions are raised, and a packet written before is refused by its version.
