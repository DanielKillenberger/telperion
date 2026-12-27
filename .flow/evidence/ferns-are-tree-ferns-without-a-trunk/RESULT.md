# Ferns are tree ferns without a trunk

27 Dec 2026, on `490291c00`, Apple M3 Max, `ci` profile. No code changed.

**The hypothesis holds.** `male-fern.json` and `tree-fern.json` are the date palm moved by rows alone. A six-step walk between them (`headless --preset date-palm --family tree-fern.json --to date-palm --to-family male-fern.json --frames 6`) has no broken step. At two metres the male fern reads as one ([picture](male-fern-2m.jpg)). At half a metre it fails on its smallest leaflets ([picture](male-fern-close.jpg)).

Fitted by eye: number of fronds, lean, bend, colour. No source for fronds per crown was found. The leaflet is 5.4 cm wide where NYBG gives 4, set wide to close the gaps the diamonds leave, and has 8 pairs of small leaflets. The date palm's `/traits/wood` physiology is unchanged, so it is not a fern's. The male fern is drawn at age 1, with a full crown, to keep the stem low.

## Gaps

| Gap | Kind | Row |
|---|---|---|
| Frond ends as if cut off | wrong | `leafletTaper` |
| Smallest leaflets are diamonds, free at the base, 8 pairs by proportion | wrong | `pinnaContinuation` |
| Fronds of a crown are alike | missing | |
| Stalk wears the bark, no scales | wrong, missing | `/material/bark*` |
| Bare stalk; `leafletFanSpread` stands in and turns the leaflets | missing | |
| No uncurling, and the crown's year is fixed | missing, wrong | `frondLife` |
| No third division | missing | `pinnaContinuation` |
| No creeping stem; one try with `basitony`, `basalStoolSpread` and `basalBudRelease` at 1 gave one plant | not reached | |
| Forest view turns distant ferns into a few large leaves | wrong | `TierPolicy` prefixes |

## Cost

`fern_cost.rs`: copy to `crates/telperion-render/examples/`, then `fern_cost male-fern.json <out> 300`.

| | One | 300, a seed each |
|---|---|---|
| Leaf triangles by level | 8,400 / 16,800 / 75,600 / 138,600 | times 300 |
| Meshed stalk and stem triangles | 28,184 | 8.5 million |
| Placements + shared leaflet | 67,200 + 9,780 B | 20 MB, leaflet shared |
| Meshed wood | 678,144 B | 203 MB |
| Drawn, forest view, low camera | | 21.1 million forced full, 12.0 million default |
| Forest view GPU bytes less post, atlas | | 223 MB full, 178 MB default |
| Grow and draw-ready, one thread | 2.0 ms best median, 12.6 to 13.0 loaded | 6.5 to 7.6 s, loaded |

**Inconclusive: frame time.** Load average was 25 to 34. 300 ferns took 37 to 77 ms and 25 ferns 57 to 63 ms, so the machine set the number. Adding 300 ferns to the forest took 63 and 82 s, mostly waiting; the cause is unknown.
