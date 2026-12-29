---
id: a-beech-s-limbs-are-measured-against-scanned-beeches
title: "A beech's limbs are measured against scanned beeches"
---

## Goal

A grown tree's limbs are compared with laser scans of real trees of its species, in numbers that say which way it is wrong. The first species is the European beech. If it helps the beech, the tree maker can use it for every species that has scans.

The sword fern was brought to its likeness this way: measured each round against a scanned plant, its mean gap fell from 1.90 to 0.38, where the scan's own plants lie 0.18 to 0.43 apart, and each round named the rule that was missing (`ferns-are-tree-ferns-without-a-trunk`).

## Acceptance Criteria

- **R1** [host] The scans, their licence and their credit are written down, read from the dataset's own page. Only data whose licence allows this use is taken. No scan, mesh or point of it enters the repository or the product; figures measured from it may, with the credit.
- **R2** [host] A yardstick reads a scanned tree and a grown one by the same definitions, on limbs above a stated thickness that the scans really resolve. It covers at least: trunk taper, height of the lowest living limb, limb angle at the trunk and further out, length and thickness of a limb by its height, how evenly limbs stand around the trunk, how a limb's children share its thickness, crown width by height, and curvature along a limb.
- **R3** [host] The scanned beeches are split in two before anything is compared: one half to compare against, one half unseen until the end. How far real beeches lie from each other is reported beside every figure. That spread is the target, not zero.
- **R4** [host] Scanned trees stood in a forest. The grown tree is given the same setting (age or trunk thickness, and neighbours), or the figure is marked as not comparable.
- **R5** [host] Today's beech is measured, and the largest gaps are listed with the rule each points to: a parameter moved within its botanical range, or a growth rule that is missing. Nothing is changed in the engine here.
- **R6** [host] Beside the numbers, the grown and the scanned limbs are drawn at the same scale and angle, eight of each, and the host judges whether the numbers say what the eye says.

## Boundaries

- Twigs and leaves are not covered: tree scans do not resolve them. They stay with photographs.
- No engine change, no new parameter, no change to a preset or starting tree.
- The figures guide a fit; they do not replace the look at the tree. A tree that scores well and looks wrong is wrong.
- Artist-made tree models are no yardstick, even where they are offered beside scans.

## Decision Context

- 29 Dec 2026, owner: "it seems to be very effective to actually climb our generator against a scanned model?" The host starts with one species, to learn whether it carries over from a fern's fronds to a tree's limbs.
- Known on 29 Dec 2026 and to be checked by R1: open leaf-off laser scans of single trees exist with fitted limb models. [Wytham Woods](https://zenodo.org/records/7307956) is CC BY 4.0. [BioDiv-3DTrees](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC12712040/) names beech among 19 species and 3,386 fitted models of broadleaved trees; the paper is CC BY 4.0, the dataset's own licence is not checked yet.
- Fitted limb models are least sure on thin limbs. R2's lower thickness comes from the data, not from a wish.

## Answered

- Down to which thickness the scans are to be trusted: 8 cm for a limb's thickness, 3 cm for its course ([RESULT.md](../evidence/a-beech-s-limbs-are-measured-against-scanned-beeches/RESULT.md)).
- The dataset taken is a third one, [Zenodo 18362577](https://zenodo.org/records/18362577), CC BY 4.0. Wytham Woods names no beech, and BioDiv-3DTrees' own page was down.
