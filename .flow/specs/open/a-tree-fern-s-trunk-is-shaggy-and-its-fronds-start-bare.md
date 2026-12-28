---
id: a-tree-fern-s-trunk-is-shaggy-and-its-fronds-start-bare
title: "A tree fern's trunk is shaggy and its fronds start bare"
after: [ferns-are-tree-ferns-without-a-trunk]
---

## Goal

Our tree fern has a fern's fronds and still a hint of a palm, because its trunk is a smooth pole. This spec adds the five things its plant has and the engine lacks. Until R1 was met it was not to be shown (host, 27 Dec 2026); it is met, and R3 and R5 are left.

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

### Built on 27 and 28 Dec 2026: R1, R2 and R4

The host accepted R1, R2 and R4 from sheet 10 on 28 Dec 2026, so the tree fern may be shown. Pictures, sources and cost: `.flow/evidence/ferns-are-tree-ferns-without-a-trunk/RESULT.md`, "The trunk". R3 and R5 are not built.

- **R4 needs no new row** (builder): `pinnaContinuation` goes on from 1 to 2. A small leaflet that divides is slimmer, so there are half as many more, and as broad as the room beside it.
- **Dead tissue is marked, not guessed from thickness** (builder): the bark's young green was read from a run's size, so a thin dead stalk turned green.
- **Relief plus loose strands, not full geometry** (host).
- **One organ serves tree fern and palm, by degree.** The tissues differ: a tree fern's stem sends [roots](https://vicflora.rbg.vic.gov.au/flora/taxon/9c9ecf70-9027-490a-b26e-add18d163bf7) down its own outside that soon hide the stalk bases; a [windmill palm](https://vicflora.rbg.vic.gov.au/flora/taxon/2d3e1bf0-2f07-4a13-98da-b1ec1c3da515) keeps the fibre of its leaf sheaths, which sometimes falls and leaves a bare trunk. Both are loose fibre with a share, a length and a wear. A [coconut palm's](https://www.fao.org/4/W7731E/w7731e07.htm) trunk bears leaf scars, so its share is zero.
- `adventitiousRooting` was tried first: it makes props that stand off the trunk.
- A dead frond's hang angle by its own vigour was tried and taken out: it swung the accepted sword fern's one dead frond to the other side.
- The rate at which a dead frond sheds, a tuft's size and number, and how far it stands off are fitted by eye; no source gives them.
- The leaf cost of 5.8 million triangles a plant is accepted for this step, with the leaflets as many as they are (host, 28 Dec 2026). Making it cheap in a forest is `a-tree-fern-s-coarse-steps-take-over-as-near-as-other-trees-do`.

## Open Questions

- How thick does a root mantle grow? *(owner: builder)* No source gives it; the strands and the flare are by eye.
