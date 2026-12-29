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

## Decision Context

Settled by the host on 29 Dec 2026, before and during the build.

- Nine new rows, each without effect at its default, and no range widened: `ovaryElongation`, `ovaryFlattening`, `wing`, `wingAt`, `wingSpread`, `wingAsymmetry`, `carpels`, `carpelSpread` and `petalody`, all under `/bloom`.
- A double flower comes from `petalody`, the share of its stamens that have grown into petals, not from more `petals`: that is the cause R3 names.
- "Today's largest" in R5 is the free-petalled flower with fruit, 2,198 triangles, the stricter reading. A flower may cost 3,297: twelve petals, 64 stamens all turned into petals and a fruit of two parts cost 3,110. The inner petals are drawn with 8 triangles each near by, half hidden as they are. A flower with a fused tube cost up to 6,070 before this work and is held to half again its own cost.
- What a far level draws changes by degree with every row: the few petals that stand for the inner ones stand evenly along the spiral they wind in, a golden angle apart so that any number of them goes round the whole flower, and a petal grows in or shrinks away.
- `carpels` runs from 1 to 2. No species on the list needs more, and a third part would cost more far off than a fruit does today.
- A maple's two keys hang joined from one stalk and do not split. Both begin at one foot, whatever their angle and wherever their wing grows, and their walls meet above it unless they point more than a right angle apart.
- Light through a wing is a spec of its own, for every fruit; the fruit shader is not touched here.

## Which species need what

Counted on 29 Dec 2026 by a text search of the 200 sheets and their saved pages, then read. A species whose pages do not say it is missed.

- Wing: sycamore, sugar, red and Japanese maple; European ash; American and wych elm.
- Flat pod: black locust, carob, eastern redbud, Persian silk tree, royal poinciana, golden chain, mopane, silver wattle, gorse, broom, rain tree, Chinese wisteria, blue jacaranda.
- Long round pod: golden shower, desert willow, oleander, pink trumpet tree.
- Double flower: Kwanzan cherry. Weeping Higan cherry, camellia, gardenia, rose of Sharon, pomegranate and oleander have double forms.

## Open

To come later, in this order:

1. The umbrella thorn's pod is coiled, and no row coils one.
2. A pod's curve, as a carob's or a laburnum's.
3. The lime's bract, one to a cluster, and the hornbeam's three-lobed one, one to a nutlet.
4. A wing is opaque and goes dark against the light, where a real one glows.
5. An elm's disc shows faint nested rings close up in the sun. The fruit shader lays its gland pattern by the direction from the fruit's centre, as on a ball, and on a disc the cells crowd into rings: without the pattern they are gone, without shadows they stay.
6. A wing's end is slightly angular from nearer than about 15 cm, and a wing has no veins, a pod no seeds showing through.
7. Nobody has looked at the new shapes in the Unreal editor. The native library's tests pass, and Unreal takes the same mesh from it.

The sycamore's keys are a little pinker and more even than a real one's warm brown: colour rows for that species' sheet, nothing to build here.

## Evidence

Under `.flow/evidence/fruit-grows-wings-and-flat-pods-and-flowers-fill-with-petals/`, all from parameters alone; the sources of the sizes are in `families.py`. The photographs are not kept here.

- Close up: `maple-lit`, `ash-lit`, `elm-lit`, `pod-lit`, `long-lit`, `kanzan-lit`. Against the light: `maple-against`, `elm-against`. On the whole tree: `maple-whole`, `pod-whole`, `kanzan-whole`.
- `studio-maple` is the Studio in a browser, `three-maple` and `three-kanzan-and-pod` are three.js.
- The 12 presets, and 10 starts of the tree maker made to fruit, keep their digest (`same.rs`).
- From 1 to 50 m the winged fruit changes from frame to frame within about 7 % of a round one, and a double flower less than a single one (`distance.rs`).
- `dist/telperion.wasm`: 1,987,794 bytes before, 1,991,329 with the wing, 1,993,332 with the pod, 1,996,129 with the double flower; 1,911,560 joined with master, which makes the module smaller, and with the palm clusters.
