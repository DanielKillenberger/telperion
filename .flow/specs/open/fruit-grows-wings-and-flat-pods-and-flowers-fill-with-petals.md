---
id: fruit-grows-wings-and-flat-pods-and-flowers-fill-with-petals
title: Fruit grows wings and flat pods, and flowers fill with petals
---

## Goal

The fruit of a maple, ash, elm or lime has its wing, a legume's pod is long and flat, and a garden cherry's flower is double. Today a fruit is only a round or stretched body, and petals stand in one ring of at most 12.

Who asked: the owner wants 200 species in 1.0 (29 Dec 2026). The host saw the lack on the first trees of the series the same day: the sycamore maple bore green balls, the golden chain tree short pods, the Kwanzan cherry flat discs.

Likely touched: the maples, ashes, elms, lime, hornbeam; golden shower, royal poinciana, silk tree, black locust, carob, tamarind, redbud; double cherries and roses. The builder counts them from the species' sheets.

## Background, read in the parameter table on 29 Dec 2026

- A fruit is the ovary grown by `/bloom/ovaryExpansion` and `/bloom/axialExpansion`, which stops at 4; a pod needs about 6 or more.
- No row flattens a fruit or draws part of its wall out into a wing.
- `/bloom/petals` runs from 1 to 12 in one ring.

## Acceptance Criteria

- **R1** An ovary's wall grows by its own law unevenly: flatter across, longer along, and drawn out to a thin wing at one side, at two, all round or at the tip, each by degree. At nought every fruit of today is the same to the byte.
- **R2** Fruits joined in a pair, as a maple's, come from the ovary having two parts, not from a species rule.
- **R3** Petals past the first ring stand in further rings, each a little smaller and turned, by degree from single to double, as stamens become petals in garden forms.
- **R4** Shown close beside photographs, from parameters alone: a maple key, an ash key, an elm's round wing, a golden chain pod, a Kwanzan flower. Sizes have sources.
- **R5** Studio, three.js and Unreal draw them by the paths they have. The near mesh of a fruit or flower costs no more than half again as many triangles as today's largest, and far ones cost the same as today.
- **R6** `dist/telperion.wasm` stays under its 2,000,000 bytes.

## Boundaries

- No branch on species and no fruit type to choose from: every form is a point between the others.
- Leafy bracts round a fruit (hornbeam, lime) come only if the same law gives them.
