---
id: a-tree-needs-as-much-light-as-its-species-does
title: A tree needs as much light as its species does
after: [a-clear-trunk-comes-from-the-tree-s-neighbours]
---

## Goal

`/traits/wood/lightHalf` is the share of full light at which a leaf works at half its best. It decides how deep in the shade a shoot still pays. Oak, birch and willow carry values that make them about as shade tolerant as a beech, and they are light-demanding trees. This gives each species the value its own light need calls for. Parked by the host on 28 Dec 2026: it changes the leaf of three species so much that each needs a new fit.

## Acceptance Criteria

- **R1** Every shipped species' `lightHalf` rests on a source: a measured light response of the species or a near relative where one is found, else its place in the published ranking of shade tolerance below, and the preset says which.
- **R2** No light-demanding species has a lower value than a shade-tolerant one.
- **R3** `pMax` moves with it so that a leaf in full light makes what it made before, unless a source says otherwise.
- **R4** Oak, birch, willow and any other species whose leaf area moves by more than 10 % is refitted against its photographs and judged by eye at 40 and 80 years, two seeds each.
- **R5** The default (0.111) is looked at too: a species started without a value of its own gets it.

## Boundaries

- `/traits/wood` rows move only with a cited source. The ranking orders species; it does not measure `lightHalf`.
- The law by which a limb is given up is not part of this.

## Decision Context

**What we ship against what is published.** Shade tolerance from Niinemets & Valladares 2006, "Tolerance to shade, drought, and waterlogging of temperate Northern Hemisphere trees and shrubs", Ecological Monographs 76, 521-547, Appendix A, on a scale from 0 (none) to 5.

| Species | Shade tolerance | `lightHalf` today | On the line from pine to beech |
|---|---|---|---|
| Weeping willow | 1.35 | 0.111 (default) | 0.32 |
| Scots pine | 1.67 | 0.3 | 0.3 |
| Silver birch | 2.03 | 0.135 | 0.27 |
| Oregon white oak | 2.4 | 0.095 | 0.25 |
| Cherry (*Prunus avium*) | 3.33 | 0.111 (default) | 0.19 |
| Japanese maple | 4.19 | 0.111 (default) | 0.125 |
| Norway spruce | 4.45 | 0.12 | 0.10 |
| European beech | 4.56 | 0.095 | 0.095 |

The rows of oak and willow were read through a machine summary of the appendix, the others word for word; check those two again. Only the pine's value rests on a measurement (Aalto 1998, Silva Fennica 32, 321-337, in its preset). The last column is a straight line between pine and beech by the ranking. It is a guess at the size, not a source.

Not read, and the first places to look: Aalto & Juurola 2001 for birch (Boreal Environment Research 6, 53-64; the PDF's old address is gone) and a Central Washington University thesis with light responses of *Quercus garryana* seedlings (2015).

**What it does.** Medians of 8 trees at 80 years with the last column's values and `pMax` moved as in R3, on the limb law of 28 Dec 2026 before its mend:

| Species | Height, m | Crown radius, m | Leaf, m2 |
|---|---|---|---|
| Oregon white oak | 15.2 to 13.4 | 9.0 to 6.5 | 447 to 181 |
| Silver birch | 30.6 to 27.2 | 6.6 to 5.7 | 291 to 167 |
| Weeping willow | 13.2 to 11.8 | 7.3 to 5.4 | 658 to 183 |
| Yoshino cherry | 10.1 to 9.8 | 4.7 to 4.3 | 184 to 114 |
| Japanese maple | 7.2 to 7.2 | 5.4 to 5.4 | 305 to 271 |

At 0.3 the birch's low arc and the oak's level low limb are gone without any other change, which is how the fault was found. The crowns also turn thinner, so this alone does not make a better tree.

**Who inherits it.** Every tree that starts from one of these presets takes its light need along: the species found by search, saved trees, and any new species fitted from an oak, a birch or a willow. A species that names no value gets the default, which is nearer a shade tree than a light-demanding one. Trees already saved keep their numbers; whether they should follow is for this spec to decide.
