# Sprays of scale and awl conifers: what today's parameters reach

29 Dec 2026, engine a83c6fefce4f7867. Young trees (10 to 14 years), half a metre of crown in the picture, one parameter changed at a time from hinoki, western red cedar, sugi and giant sequoia as made in the series or as they stand in the start library.

## Finding

The feathers of fine needles came from the starts, not the engine: each leaf carried 24 to 48 leaflets on a rachis of 35 to 55 mm. With `leafletCount` 1 and `rachisLength` 0 the engine's own conifer shoot is drawn.

- **Forked cord** (sugi, giant sequoia): reached. By their sheets Italian cypress, Monterey cypress and Norfolk Island pine should be the same case; not tried.
- **Flat forked fan** (hinoki, western red cedar): reached only with `oppositeLeaves` 0 and scales of 8 mm, where the sheets say paired and 1 to 4 mm.

## Rows swept

| Row | Values | Effect |
|---|---|---|
| `leafletCount`, `rachisLength` | 1, 0 | decides it: a shoot in place of a feather |
| `oppositeLeaves` | 0, 0.5, 1 | 0 opens the fan, 0.5 half closes it, 1 leaves a bare cord |
| `sprayFlatten` | 0.6 to 1; sugi 0.35, 0.7 | opens the fan; on sugi 0.35 little, 0.7 flat tufts |
| `scaleAppress` | 0.6, 0.92, 1; cords 0.3 to 0.8 | 0.6 narrow fans; hardly seen on cords |
| `element/length` | 4, 5, 6, 8, 12 mm | 4 mm a small toothed leaf, 8 mm a forked fan, 12 mm coarser |
| `element/width` | 2 to 4.2 mm | little |
| `sectionRoundness`, `leafSplay`, `forwardLean`, `curl` with `cup`, `scatter` | one other value each | hardly seen |
| `pinnaContinuation` | 1 | finer feathers, no fan |
| `tipSharpness` 0 with `baseFullness` 1 and `widestAt` 0.4 | | refused; not tried apart |

At full age the crowns of hinoki and sugi are thinner with one leaf per place; the fit has to grow more shoots.

## What the flat fan lacks

`crates/telperion-core/src/pipeline/grow/spray.rs`, `build_conifer_frond`:

1. Both fan rows are multiplied by `1 - oppositeLeaves`, so paired scales cancel the fan. Real scales of both species are paired.
2. A shoot carries 100 to 144 scales per 14 to 15.5 cm whatever their size. The fan's eleven branches are together 4.7 shoots long, and each is shortened until its scales overlap. At 4 mm the main branch is about 4 cm. The number should follow from branch length over scale length: about 480 scales at 4 mm by arithmetic, three to four times the triangles close up, not measured.

Lesser: one fixed pattern for every shoot, and pointed scales where hinoki's are blunt.

Recommendation, not approved: both in one engine change, its cost measured (asked of the host, 29 Dec 2026).

## The limb that stands out

`sympodialAbort`, which the fit had moved off zero (hinoki 0.13, red cedar 0.06), and for the redwood's second stem `basitony` (0.26). Mended in #535 (`the-fit-gives-no-tree-a-second-leader`).
