---
id: a-tree-fern-s-crown-has-two-storeys-and-its-dead-fronds
title: A tree fern's crown has two storeys, and its dead fronds shrivel
---

## Goal

Two things still tell our tree fern from the photograph from Lane Cove River. Its dead fronds are dry and shrunken, ours keep their full leaflets while they hang. Its crown has a flat ring of last year's fronds and an upright fresh flush above it, ours is one even cone. Parked by the host on 28 Dec 2026: the ferns are done for 1.0.

## Acceptance Criteria

- **R1** [host] A dead frond shrivels: the longer it has been dead, the more its leaflets have shrunk and curled.
- **R2** [host] The crown shows its flushes: last year's fronds lie in a flat ring, this year's stand upright above them.
- **R3** [inferred] Every new row acts by degree and is dormant at its default. The 12 shipped trees, the sword fern and the male fern are the same to the pixel.

## Boundaries

- No species or template branch, and no cap on leaflets.

## Decision Context

Read in the code on 28 Dec 2026. Nothing was tried, and no botanical source was read.

- **Shrivelling.** The engine knows how long a frond has been dead, in lives of a living one (`Frond::past`, `foliage/rosette.rs`), and lets its stalk give way by it (`skirtWilt`). Its leaflets are only recoloured, and fall by `leafletLoss`. The cause to build on is water lost with that same time.
- **Two storeys do not follow from the rows there are.** A frond leans by its place among the living fronds (`rosettePitch` and `rosettePitchSpread` over its rank in `fronds`), not by its age in years. So fronds of one flush are spread over the cone as evenly as any others. The flush itself is there: a crown makes the year's fronds while its stem elongates, 18 a year for our tree fern (`rosetteFronds` 36 over `frondLife` 2).
- The cause to build on: a frond sinks with its age in years. Fronds of one flush come out up to 226 days apart, so whether that alone parts the crown into two storeys has to be tried. How much of today's lean by rank goes over to lean by age would be the degree.
- How long a flush takes is no row: `elongation` is one number for every tree (`grow/convert.rs`). A shorter flush would bring its fronds closer in age, so this may be needed too.
- To mend along with it: without dead fronds, `leafletLoss` can count the fading oldest living frond as dead (`Frond::past`). Seen in the code, not run; accepted for 1.0 by the host on 28 Dec 2026.
