---
id: a-tree-fern-s-trunk-is-shaggy-and-its-fronds-start-bare
title: "A tree fern's trunk is shaggy and its fronds start bare"
after: [ferns-are-tree-ferns-without-a-trunk]
---

## Goal

Our tree fern has a fern's fronds and still a hint of a palm, because its trunk is a smooth pole. This spec adds the five things its plant has and the engine lacks. Until R1 is met it is not one of the species, and neither the website nor the film shows it (host, 27 Dec 2026).

## Acceptance Criteria

In the order in which each takes the palm away, judged by eye on the photographs. Each can be built and merged alone.

- **R1** [host] **A shaggy trunk.** The trunk is covered by hanging root fibre, thicker toward its foot, and its outline is ragged. Dead stalks without their leaflets hang from it at uneven angles. Beside the photographs from Lane Cove River and Toulouse the whole plant is no longer read as a palm.
- **R2** [host] **A bare lower stalk.** The lowest part of a frond's stalk carries no leaflets, and the leaflets above it keep their own angle. The crown's middle is open and shows its stalks.
- **R3** [host] **Leaflets that curve toward the frond's tip,** in the plane of the frond, more at their own tip than at their foot.
- **R4** [host] **A third division.** The small leaflets divide once more, by degree, and the coarser steps still look like the same frond.
- **R5** [host] **Wool on young stalks.** A rolled frond and the foot of a young stalk are covered in brown hair that thins as the frond opens.
- **R6** [host] Every new row acts by degree and is dormant at its default, and every shipped tree is byte for byte as it was. Each part states its cost for one plant and for 30.

## Boundaries

- No species or template branch, no modelled leaf, no imported picture.
- The fibre of a palm's dead leaf sheath has its own spec, `the-base-of-a-dead-leaf-frays-into-fibre-around-the-trunk`. If one kind of loose fibre can serve both, it is built once.
- Brown scales on the stalk are proposed in `ferns-are-tree-ferns-without-a-trunk`. R5 and they may be one organ.

## Decision Context

Read in the code on 27 Dec 2026. The causes are proposals: no botanical source was read for them yet.

| | What the engine does today | Cause to build on |
|---|---|---|
| R1, dead stalks | `leafletLoss` stops when a frond dies: `rosette.rs` caps a frond's age at the oldest living one's. So every frond of the skirt keeps its leaflets. All hang at the one `skirtPitch`, and a dead stalk stays as green as a living one | The same loss goes on after death. This may need no new row. Also: a dead stalk withers in colour, and each hangs by its own keyed draw |
| R1, root fibre | `leafBases` draws short stubs, `flareRadius` widens the foot smoothly; nothing hangs from a trunk | The stem sends roots down its own outside, more the longer a stretch has stood. Trunk thickness toward the foot follows from it |
| R2 | The leaflets start at the stalk's foot. `leafletFanSpread` leaves it bare but also turns the leaflets into a fan | The stalk grows a stretch before it lays its first leaflet |
| R3 | `/element/curl` bends a blade out of its plane only | One side of a leaflet grows longer than the other |
| R4 | `pinnaContinuation` divides a leaflet once | The same division, one order down |
| R5 | No hair organ on wood was found | Hair laid down in the bud and spread apart as the stalk grows |

- Different seeds: roots, dead stalks and wool each take their own keyed draw.
- Today's cost, for comparison: 2,812 leaflets, 4.35 million leaf triangles at the finest step, 754,000 from about 8 m, 3.7 MB of wood, 7.5 ms to grow. R4 multiplies the finest step; R1's fibre is a new cost on every tree fern in view.

## Open Questions

- Is the root fibre geometry, or the bark's relief with a few loose strands at the outline? *(owner: host)* The outline is what R1 asks for, and relief alone does not move it.
- What do sources say on how thick a root mantle grows and how long the bare stalk is? *(owner: builder)* Not looked up.
