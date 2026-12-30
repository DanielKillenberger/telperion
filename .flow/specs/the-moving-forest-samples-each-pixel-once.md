---
id: the-moving-forest-samples-each-pixel-once
title: The moving forest samples each pixel once
after: [the-moving-forest-keeps-its-edges]
---

## Goal

Keep the small leaves across the creek and the fine twigs against the
sky without spending four samples on every pixel.

## Acceptance Criteria

- **R1** Draw one sample with eight centred offsets and shared chance
  coverage for thin wood, leaves and transitions. Reproject, constrain
  by nearby colour and reduce reuse at disocclusions. At rest the
  picture settles. Keep explicit sample offsets independent.
- **R2** Omit the extra leaf depth draw. Keep wood and ground depth.
- **R3** Use the cross-section of the grown shoot for its coarsest
  silhouette. Keep flat shoots fixed. Check a flatter specimen, a
  different sun direction and a camera turning past backlit needles.
- **R4** Split large projected groups at 12 pixels, scaling the padded
  diameter by the square root of relative face area only for
  blades narrower than 2:1. Preserve the existing
  near and skyline detail continuously. Check the moving
  birch, far bank and newly uncovered background against four samples.
  At most 549 bank reversals above four codes on the same walk.
- **R5** During a slow walk retain alternate near shadow maps at full
  detail with their fitted light. Keep the highlights in a smaller
  reflection. Compare the changes separately and together.
  Measure repeated curve points before sharing them. Limit the
  expanded leaf cache when there is no second leaf draw. A leaf past
  the cache still draws, and the same picture needs no extra leaf
  capacity when only the record cache grows. Store the selected
  leaf in 20 bytes, retaining its wind limb, mesh morph and all
  ten bits of the group transition in the main view and mirror.
  Reserve an extra eighth on the first streamed selection in the
  single-sample woodland. Turn into a denser stand and check the
  first larger draw against its requested count and the frame limit.
- **R6** Measure the whole windy walk and turn at 2560 × 1440 on the
  RTX 3080. Aim for 15.5 ms. Keep median time at most 16.7 ms, at
  most 5% above 20 ms and the driver peak at most 1500 decimal MB.
- **R7** On the first walk and turn without rehearsal, emit every
  selected wood span on all 391 frames. When an output would run
  short, spend less on roundness in that frame, thin tubes first.
  Keep requesting full detail. Check the branch on frame 127 and
  the sunlit trunk on 313 against the same view with ample space.
  Keep room for closely carved trunks when present. Otherwise let
  the shared near output start smaller and grow on demand.
  Measure the cost and the near output separately.

- **R8** Keep the opening pose under the still through the first
  confirmed complete wood draw. On the first refresh after a second
  release the available draw and record a timeout if still short.
  Repeat on resize and rebuild, never during a walk. Measure the
  added time against the ten-second opening goal.

- **R9** Share the sides and crest of each standing strip at each
  end. Keep its own tangent, position, packed normal, coverage,
  chart and cut. Compare four matched views, the near shadow,
  the mirror and the walk before judging time and memory.
  Account separately for joining the finer twigs and closed wood.

- **R10** At the creek opening keep the upper bark of the nearby
  pines orange-brown in shade. Compare both banks under the same
  light. Change only the stand’s material values. Recheck the pale
  leaves against the oak fork after joining the new trees.

## Boundaries

Keep one renderer, native resolution and the lighter phone settings.
Leave growth, species, blade outlines and packed normals alone.
Check both the growing landscape and the composed stand.

## Decision Context

The host accepted the moving comparison on 30 December 2026 and
requested a draft stacked on the moving forest. The trial gave 81
bank reversals against 7325 in the original walk. See the
[measurements](../evidence/the-moving-forest-samples-each-pixel-once/RESULT.md).

## Checks

| Change | Proof |
| --- | --- |
| Coverage and history | Walk, turn, wind and pause |
| Shoot geometry and groups | Two sections and two sun angles |
| Shadows and reflection | Matched timing, memory and motion |
