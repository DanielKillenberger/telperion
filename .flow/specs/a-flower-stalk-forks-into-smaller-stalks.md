---
id: a-flower-stalk-forks-into-smaller-stalks
title: A flower stalk forks into smaller stalks
---

## Goal

A flower cluster's axis bears flowers only. In many trees its side stalks are axes themselves: they fork once or more before they bear a flower, as in rowan, elder and mango.

Found by the tree check on 23 Dec 2026 while it was being built. Parameters cannot reach it; the tries are below. The owner named flowers in the wrong place as one of the faults that make a species not good enough.

## Acceptance Criteria

- **R1:** On a tree with 60 flowers a cluster, a test counts the points at which its stalks fork. It is 0 today at every value, and rises by degree with the new parameter.
- **R2:** `/bloom/stalkBranching` (share, 0 to 1) acts by degree on every tree: how readily a side stalk of a flower cluster forks into smaller stalks before it flowers. At 0 every shipped preset's tree is as before; this means the tree at rest. In wind every flower on a shared axis now moves with the limb at its cluster's seat, so 373 of Telperion's 9,472 flowers and axes and 3,170 of Laurelin's 15,963 follow another limb than before (host, 24 Dec 2026).
- **R3:** Rowan-like flowers on the evidence's tree are drawn again beside a photograph, and the clusters read as heads of small groups on forking stalks.
- **R4:** Stalks stay joined at every fork, close up and at every detail step, in the Studio, three.js and Unreal, with the cost of a tree in full bloom measured before and after. Exported models have no flower stalks at all yet; that is a spec of its own (host, 24 Dec 2026).
- **R5:** The number of flowers a cluster may hold has no limit of its own (AGENTS.md, "No artificial limits"). Today `/bloom/florets` stops at 64, and a rowan holds about 250. If that limit rests on a real one of the format, the spec's result says which.

## Boundaries

- No species or template branch, in the grower or the renderer.
- Refitting library species is not part of this; the species builder does it afterwards.

## Decision Context

- Cause, not shape: it is the propensity of a cluster's side bud to grow on as an axis before it flowers, not the outline of the cluster.
- An organ that exists: the cluster has one axis and unbranched stalks today; no row lets a stalk bear stalks.
- Different seeds: each side bud draws for itself, so clusters differ within a tree and between seeds.
- The fault was named by the session that built the check, not by an independent judge. Evidence and picture: `.flow/evidence/the-tree-check-knows-an-engine-gap-and-writes-its-spec/`.
- Seven rows were tried at four values each: `florets`, `rachis`, `pedicel`, `pedicelVariation`, `spread`, `spreadVariation`, `droop`. Each moves the flowers; none gives a side stalk stalks of its own.
- 1.0 does not wait for this; species that need it wait or are replaced (host, 24 Dec 2026).
- A bud takes a bearer only where its own stalk then keeps heading outwards and is shorter than the rest of the bearer; otherwise the next neighbour, or it stays on the axis, so a few stalks stay there at 1 too (host, 24 Dec 2026).
- "A smaller stalk is shorter than the rest of its bearer once it has fully forked, at every spread and every variation. While its joint is still sliding out from the axis there is no such promise: it starts as long as it was on the axis, and where stalks differ in length it may be longer than the rest of its bearer. R2's by-degree rule comes first: a stalk never jumps to another bearer, and its flower never jumps, as the parameter rises." (host, 24 Dec 2026). The most a sliding stalk was longer, as a share of `/bloom/pedicel`, over `stalkBranching` 0.05 to 1 with 60 clusters of 60 and of 250 flowers; at 1 none is longer:

  | `pedicelVariation` | `spread` 30 | `spread` 65 | `spread` 90 |
  | --- | --- | --- | --- |
  | 0 | 0.7 % | 3.9 % | 7.9 % |
  | 0.2 | 7.5 % | 6.7 % | 15.3 % |
  | 0.3 | 10.6 % | 10.1 % | 14.9 % |
  | 0.6 | 20.2 % | 21.1 % | 19.9 % |
  | 1 | 24.7 % | 27.0 % | 27.7 % |

- The smaller stalks leave at half of `/bloom/spread`, without a row of their own (host, 24 Dec 2026).
- The flowers of one stalk draw together, by a fixed share fitted beside a rowan, without a parameter of its own (host, 24 Dec 2026). With every flower kept in its place the forks stood right but the head still read as one ball from the front.
- A flower that leaves its own axis in the wind is a fault, so the new motion holds for every cluster with a shared axis, not only for forking ones (host, 24 Dec 2026).
- The C interface keeps its version although `TelperionStalkParams` grew by one number: header and library ship together (host, 24 Dec 2026).
- Thickness was left out (host, 24 Dec 2026).
- The 64 flowers rested on the shader's search for a cluster's axis, not on the format. The axis is repeated every 64 flowers instead (host, 24 Dec 2026).
- The result, with counts, pictures and times: `.flow/evidence/a-flower-stalk-forks-into-smaller-stalks/RESULT.md`.

## Open Questions

None.
