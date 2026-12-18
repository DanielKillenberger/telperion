---
id: botanical-fruit-realism
title: Fruit form, weight and cuticle
after: [botanical-fruit-maturation]
---

## Goal

Daniel vetoed the ornamental spheres on PR #276 after visual audit s-1464.
He approved a realism pass on the same unmerged branch, preserving the
previous bark-contact fix. The parent owns review and independent visual
QA. Compare with 17538639f for this delta and eaac34859 for dormancy.

## Decision Context

The original closed lathe spent 266 vertices on convex ellipsoids. A
two-ring pedicel could only draw a line. Its rotation could never exceed
one radian and an upright stalk carried no torque. The shared material
changed pigments and polish but left the reflection normal smooth.

Use the existing continuous parameters first. Keep one skin and one
development record per placement. Redistribute latitude samples into the
pedicel basin, shoulder and blossom end. Vary longitudinal growth with
axial versus lateral expansion. Blend adjacent integer floral orders
around the seam to carry fractional petal counts into ribs and the
persistent sepal ring. Let the floret's keyed radial frame orient uneven
growth. The proximal pole stays at the stalk endpoint. Include negative
basin offsets in ground clearance and keep the tessellated skin closed.

Turn through a load-dependent fraction of the available angle toward
gravity. Use the seeded radial frame for initial departure from upright.
A loaded pedicel curves between the same two joints. Preserve zero load,
the existing sessile seat and the ordinary shader. Add filtered directional
pigment, lenticels, cuticle slopes and distinct pole treatments to the
existing shared material functions. Evaluate fine work only where resolved.

## Acceptance Criteria

- R1. A neutral clay apple shows shoulders, stem cavity, hanging stalk and
  recessed calyx. Verify mesh closure and continuous floral order. Show
  elongation with a pear-necked fig and longitudinally ribbed cacao pod.
- R2. Inspect citrus rind relief, irregular old-wood Jabuticaba clusters
  and Rowan branch and crown views. Use orchard-scale proportions,
  multiple seeds and 1024² RTX stills. Keep twig studies off old wood.
- R3. Exercise eight live streaming Forest trees. Match all eleven shipped
  meshes, Yoshino controls and dormant SPIR-V. Measure idle ABBA, require
  ≤0% change, and keep the Wasm ceiling at 1,338,000 bytes. Check all 14
  remote jobs. Keep the PR in draft.

| Proof | Location |
| --- | --- |
| Geometry and measurements | [Realism results](../evidence/botanical-fruit-maturation/REALISM.md) |
| Images and delta for host QA | Ignored raw directory in the same evidence folder |
