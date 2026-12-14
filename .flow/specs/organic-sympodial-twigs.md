---
id: organic-sympodial-twigs
title: Organic sympodial twigs with natural nodal curvature and woody taper
after: [smooth-organic-twigs]
---

## Goal

A carried twig reads as a living woody shoot in a close-up: it curves along its whole length, zig-zags a little at its nodes, forks into shoots that curve as it does, and thins from its collar to its tip. On `d834c2460` a twig was two to four ruler-straight 0.36 m rods meeting at crisp joints, and most forks were one straight stick. The owner's reference is `.flow/references/oak-quercus-robur/S4-robur-frosted-twig-spray.jpg`.

The first build of this spec (checkpoint `e853d255b`) was rejected by the host on its macro close-ups, for two defects this spec now names as criteria: coat-hanger elbows of 50° to 90° between dead-straight 15 to 25 cm rods, and ruler-straight sub-millimetre forks 25 to 35 cm long.

## Acceptance Criteria

- **R1, a shoot curves and never folds.** In `crates/telperion-core/src/pipeline/grow/twigs.rs` and `twig_steer.rs`, with no species branch and no new catalogue parameter:
  - A full-detail shoot is laid at internodes of about 17 cm (longer on long whips and needled shoots), as many as its length takes, with no ceiling on their number.
  - Every joint between two internodes is a smooth C¹ bend, from no turn at all upward, at a fixed radius. No joint is drawn crisp.
  - The turn from one internode to the next is eased smoothly up to a rate per metre of shoot, so no draw of arch, wander, droop and nodal offset can fold a shoot, and a weeping whip still falls to plumb over its length.
  - Every shoot has its own arch, never under two fifths of the most, so no shoot is ruler straight.
- **R2, forks are shoots.** A fork is laid by the same internode law as its bearer and steered the same way, so a fork long enough for two internodes has them. It starts at 0.72 of its bearer's radius there. All twig wood thins with its distance from its collar and never thickens outward.
- **R3, nothing detaches and the wood stays in budget.** Every twig stays rooted to its bearer and every spray seated on emitted wood within 0.5 mm, at full detail and at the coarse floor (`attachment_tests`, `organic_twigs`). The coarse draw (`min_wood_radius = 0.014`) keeps its curve points unchanged. Full-detail wood stays under the caps `organic_twigs.rs` holds for the six species.
- **R4, the six species are measured.** `crates/telperion-core/tests/organic_twigs.rs` asserts on Japanese maple, Oregon white oak, silver birch, European beech, weeping willow and Norway spruce: no break of heading at a joint, no node turning over 18°, no shoot turning over 32° within 8 cm of itself (50° on the two weeping species), under 0.5% of shoots bowing less than 1% of their length, a median bow over the straight shoots of before, no corkscrew, half the forks of the three broadleaves with more than one node, contact within 0.5 mm, the wood caps, and exact repeats of a seeded build.
- **R5, the look is proved on the GPU.** Matched before (`d834c2460`) and after stills of all six species, whole and close, bare and in leaf, and macro close-ups about 1 m across of the oak and the maple, are rendered on the local RTX 3080 and every one is viewed. The sheets a verdict rests on are committed beside `RESULT.md`.

## Boundaries

- The change is the twig layer: `grow/twigs.rs`, the new `grow/twig_steer.rs`, `tests/organic_twigs.rs`, `docs/generation-limits-inventory.json`, this spec and its evidence.
- Not touched: `crates/telperion-core/presets/**`, `src/material/**`, `grow/{traits_form.rs,traits.rs,trait_curves.rs,sinks.rs,crown_tests.rs}`, `crates/telperion-render/**`, `crates/telperion-ffi/**`, `plugins/unreal/**`, `apps/**`, and `tests/pins/oregon-white-oak.json`. Two sibling builds own them.
- A twig's length, number and base radius stay what the species' rows and the grower give. A species whose twigs should be shorter or stouter is a preset change, outside this spec.
- Structural wood is not changed. Its limb tips end in a short hook on `d834c2460` as here (`RESULT.md`, "Found, not changed").

## Decision Context

- **Sprays are rigid, so the wood under them is straight.** `foliage_pack.rs` seats a spray on the chord of a bearing span and shrinks it to the span's length. A shoot drawn as one continuous curve would leave its sprays off the wood, so a shoot is straight internodes joined by bends, and each bend costs the spans beside it some length. Every choice below trades curvature against that length.
- **A bend at a fixed radius of 20 cm, taking at most 0.3 of the shorter internode.** A radius in proportion to the internode (1.5 times it, the first version) gave long-internode species long bends: the birch lost 8% of its leaf area and the spruce 7%. At 20 cm the spruce gains 8% and the birch loses 4% (`RESULT.md`).
- **The turn limit is a rate, 2.9 rad a metre, not an angle.** A limit of 28° an internode removed the elbows and also the willow's curtain: its 47 cm internodes could no longer follow a droop of 4.6, and the crown rounded out. As a rate the willow weeps as before and short internodes turn no more than they did.
- **Internodes lengthen from base to tip by a quarter either side of their mean.** The checkpoint shortened them toward the tip by 48%, which put the shortest spans, and so the smallest sprays, at the lit outside of the crown.
- **Forks at 0.72 of the bearer and a taper by distance, `r0 / (1 + s / 0.45 m)`.** On the checkpoint over half the twig nodes sat at the living floor of 0.54 mm, which is where the hairlines came from. Now the median twig node is 1.9 to 2.7 times the thinnest on the five broadleaves.
- **Steering moved to `twig_steer.rs`.** `twigs.rs` was 795 lines on the base and 1,086 with the steering in it; it is now 876 and the steering 181.
- **`attachment_tests.rs` is as on the base.** The checkpoint loosened `reduced_spruce_keeps_the_crown_density_before_prefix_thinning` from 0.01 to an `f32` ULP bound. The test passes unloosened on this build, so the change is dropped.
- **The cost.** Against the base, full-detail curve points change by -2% (willow) to +54% (beech) and whole-tree wood triangles rise 12% (willow) to 74% (beech), and both fall on every species but the spruce's triangles against the rejected checkpoint. Build time is within its noise.
