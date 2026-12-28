---
id: ferns-are-tree-ferns-without-a-trunk
title: Ferns are tree ferns without a trunk
---

## Goal

The engine grows ferns that hold up half a metre from the eye, as points of the one tree space: no fern branch in the generator or renderer, no modelled leaf, no imported picture.

The first pass (27 Dec 2026) reached, from the date palm and by rows alone, a male fern that reads as one at two metres, and a straight walk of six steps from a tree fern to it. Four faults stood in the way at half a metre. This spec mends those four and stops there. Points, pictures and costs are in the [evidence](../../evidence/ferns-are-tree-ferns-without-a-trunk/RESULT.md).

## Acceptance Criteria

- **R1** [host] A frond's leaflets shorten to its tip and to its base, and the longest pair follows from two causes, never from a row that places it. One law with one fixed exponent gives the male fern (NYBG: 25–35 pairs, the 5th or 6th the longest at 13 cm, the lowest 8 cm), Dicksonia and the date palm. Checked on paper before code.
- **R2** [host] The smallest leaflets are blunt, toothed and grown together at the base by the existing join, one order down. Their number follows from their own spacing, with no row of its own unless that cannot give both 8 and 14.
- **R3** [host] Each frond of a crown has one vigour from its own key, so seeds at one point give visibly different plants.
- **R4** [host] A frond's stalk has its own colour. The brown scales are proposed with a cost and not built.
- **R5** [host] The cost of each coarser step of a fern's leaflet, and the distance it takes over at, are stated; a fern of a thousand leaflets still looks like one.
- **R6** [host] Every new row is dormant at its default, on wires from 480, and every shipped tree is byte for byte as it was.
- **R7** [owner, through the host] Four magical ferns, each only a point of the space, look like something that grew. A magical property that does not reach a frond is named as a gap, not worked around.
- **R8** [host] The owner sees before and after at half a metre and two metres, and 30 ferns together of which no two look alike, before this merges.
- **R9** [owner, 27 Dec 2026: "it looks to much like a palm tree. too regular and it's missing the classic fern shape with the wavey stems"] Our sword fern, beside the Poly Haven scan at the same angle and light, is told apart only on a second look from the side and close by, or three rounds in a row gain nothing and the lack is named.
- **R10** [owner, 27 Dec 2026: "i don't like that we have tree stems at the bootom"] A ground fern shows no trunk; its fronds leave the ground a little apart. Only tree ferns keep one, tall and slender.

## Boundaries

- Later, each its own spec: a third division, creeping stems, the forest view's thinning of plants with few leaves, scales on the stalk, the gaps R7 names.
- A preset in the catalogue is the owner's verdict on a finished fern.

## Decision Context

- **Outline (R1).** `/canopy/leafletEstablishment` e in (0, 1], default 1: how much of the leafy span the frond's young tip needs to reach full strength; `leafletTaper` acts only over it, `1 - taper * max(0, 1 - t/e)`. `/canopy/leafletDecline` d in [0, 1], default 0: how much strength the tip has lost by its end, `1 - d * t^k`. The host refused a row for the place of the longest leaflet: that is an outcome. The longest pair is where the two balance.
- **k is 2, in code, not a row.** On paper it fits all three plants: male fern at taper 0.40–0.42, e 0.10–0.18, d 0.95 (5th or 6th pair the longest, base 0.60 of it); Dicksonia at 0.78, 0.5, 0.95 (longest pair 23 of 45, base 0.29); three date palm cultivars at d 0.54–0.68. A photograph of a male fern cannot separate k between 1 and 2 (3.6 % against 4.3 % rms).
- **Small leaflets (R2).** `leafletJoin` acts on the small leaflets along their midrib when `pinnaContinuation` divides the leaflet, and no longer on the leaflets along the frond. Outline and teeth are the element's own rows. The pair number stays `1 + 3L/W`: with W now only the small leaflet's length over 0.62, it gives 8 at W 5.4 cm and 14 at 3.1 cm for a 13.5 cm leaflet, so no row was needed.
- **Vigour (R3).** `/canopy/frondVariation` v in [0, 0.9], default 0. One draw from the frond's key moves its length, its leaflets and its lean together.
- **Stalk (R4).** No new row: `/material/shootRadius` with `shootRed`, `shootGreen` and `shootBlue` already colours wood by its thickness, and a stalk is thinner than any stem.
- **Scales, proposed and not built.** Papery scales on the lowest fifth of each stalk, one shared scale placed by the leaf packer. Two rows, density a metre and length, dormant at zero; colour is the withered leaf's. Estimate: 60 scales on each of 15 stalks, 8 triangles each, is 900 placements, 58 kB and 7,200 triangles a fern, under 1 % of its leaf triangles at half a metre, and one more draw call. Unknown: whether a second organ on the frond's axis fits the packer without a new kind.
- **Buried stem (R10).** `/canopy/stemBurial` in metres, default 0: the soil's own pull on a rhizome, so the whole stem stands that much lower, in metres of the finished tree at any scale. A frond the burial put under the soil climbs back by as much and comes out where its own lean brings it, so the feet spread with no row for it; one that started under the ground without burial still does.
- **The stalk's path (R9).** `/canopy/frondSag` and `/canopy/frondWander`, both default 0. Sag is the blade's weight times the length squared over the stalk's stiffness at its foot, solved with the shape it makes, so a leaning frond bends more than a standing one and the tip hangs. Wander is how far each stretch turns as it grows, drawn per frond about its side, its face and itself. With both at zero the old closed form is drawn, to the bit, and as they go to zero the solve goes to it. No bend is capped: the heaviest blade hangs its stalk straight down. A leaf joined into one blade is one sheet every frond shares, which cannot follow a frond's own path, so both rows rest there, as `leafletLoss` does; no fern here is one. A row for an S, a loop or a tip's drop was not written: those are outcomes.
- **Lost leaflets (R9).** `/canopy/leafletLoss`, default 0: leaflets die singly with the frond's age, from its foot up; half hang withered and half have fallen, at no size in their place, so no other leaf's draw moves. A frond of one blade has none to lose.
- **The stalk between leaflets (R9).** `/canopy/rachisDecline`, default 0: how far the stalk's own growth weakens with the leaflets it lays (`leafletDecline`), so that they stand as close at the tip as below. The same holds on a leaflet that divides again. With evenly spaced leaflets the tip was a bare stalk with specks.
- **Unrolling (host, 27 Dec 2026: the tree fern "still reads as a palm", with "curling young ones in the middle").** `/canopy/frondUnrolling`, default 0: the share of its life a frond spends unrolling. It is made as a coil, its tip inmost, and opens from the foot; what is still rolled is short and its leaflets small, and both grow as they open. How many curled fronds a crown shows follows from how many it makes in that time. The coil's angle is the root of the length still rolled, as turns that lie on each other hold; its two and a half turns and the rolled part's 0.3 of its size are in code, set by eye. The share runs from the moment the frond comes out of the bud, so the crown changes by degree from zero on. Weight and ground act on the stalk that is really there: a rolled frond is short and light. A frond joined into one blade is made open. The tree fern itself is not finished: its shaggy trunk is among the evidence's gaps. This was named for a later spec and moved here at the host's word.

## Open Questions

- **Are the brown scales built next?** *(owner: host)* The proposal above has the estimate.
