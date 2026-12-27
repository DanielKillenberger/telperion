---
id: ferns-are-tree-ferns-without-a-trunk
title: Ferns are tree ferns without a trunk
---

## Goal

The engine grows ferns that hold up half a metre from the eye, as points of the one tree space: no fern branch in the generator or renderer, no modelled leaf, no imported picture.

Measured on 27 Dec 2026: from the date palm, by rows alone, `tune` reaches a male fern that reads as one at two metres, and a straight walk of six steps from a tree fern to it, each a plant that could stand. The points, pictures and costs are in the [evidence](../../evidence/ferns-are-tree-ferns-without-a-trunk/RESULT.md).

## Acceptance Criteria

All inferred from the owner's question; the host has settled none.

- **R1** [inferred] A frond's leaflets shorten to its tip and to its base, the longest pair where the species has it. At the male fern's point the lengths match NYBG's: the lowest pair 8 cm, the 5th or 6th of 25–35 the longest at 13 cm.
- **R2** [inferred] At half a metre the smallest leaflets are blunt, toothed and grown together at the base, beside a photograph.
- **R3** [inferred] Fronds of one crown differ in length, lean and bend by keyed draws, so seeds at one point give visibly different plants.
- **R4** [inferred] A frond's stalk has its own colour and carries the scales at its base; the stem keeps its bark.
- **R5** [inferred] Every new row is dormant at its default, every shipped preset keeps its bytes, and walks through each row show no pop.

## Boundaries

- Later, each its own spec: uncurling, a third division, creeping stems, the forest view's thinning of plants with few leaves.
- A preset in the catalogue is the owner's verdict on a finished fern.

## Decision Context

Proposed, nothing built. Each entry names the cause in the plant.

1. **Outline of the frond (R1).** The leaf's growing tip makes each later pair with less growth left, and the lowest pairs stop early. `leafletTaper` holds only the second half. Two rows: `leafletLongest` in (0, 1], the share of the leafy span where growth peaks, default 1; `leafletDecline` in [0, 1], the share of its size the last pair gives up, default 0. With m the first, t the station: `1 - taper*(m-t)/m` below m, `1 - decline*((t-m)/(1-m))^k` above. At m = 1 and no decline this is today's law. The male fern sits near m = 0.18, taper 0.4. k is unknown and is fitted to a photograph once, never a row.
2. **Smallest leaflets (R2).** They stay joined where the blade between them never stops growing. `leafletJoin` already says that for a palm and is dormant beside `pinnaContinuation`; let it act one order down, on the small leaflets along their midrib. Take outline and teeth from the element's own rows, with more than today's two stations. Stop `leafletTaper` acting inside a leaflet. Their number is tied to the leaflet's proportions (`q = 1 + 3L/W`), 8 pairs here; whether spacing needs a row is open.
3. **Difference between fronds (R3).** Each frond was made in its own weeks of light and food. One row, the spread of a frond's vigour, drawn on the frond's key, moving length, lean and bend together.
4. **Stalk (R4).** The stalk is green leaf tissue, not bark. Leaf-stalk colour rows, and a scale density at the base. How scales are drawn at a sound cost is unknown.

Checked against the code:

- Pair number, four triangles and the taper inside a leaflet: `foliage/pinna.rs`, `pinnules` and `divide`.
- `fronds()` in `foliage/rosette.rs` draws no random number.
- A growing crown's year is fixed in `grow/convert.rs` (`budburst: 0.0, elongation: 226.0`) with a whole age, so `frondLife` never shows a frond emerging; four dates in one spring drew one plant. An uncurling spec starts there.
- A low crown that is years old is reachable: at age 10 with `frondEstablishment` 8 the stem stays lower than without. `shootMaxM` cannot go below 5 cm a year.

## Open Questions

- **Build 1 to 4, in that order?** *(owner: host)*
- **Is `leafletLongest` a cause or an outcome?** *(owner: host)* It is a measured place, not a count. The alternative is one growth curve over the frond with no free place, which cannot fit the male fern and the palm both.
- **May the near fern cost about 390,000 leaf triangles?** *(owner: host)* An estimate: 14 pairs, 12 triangles each side, 1,050 leaflets, against 138,600 today.
