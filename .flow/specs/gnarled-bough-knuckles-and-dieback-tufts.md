---
id: gnarled-bough-knuckles-and-dieback-tufts
title: Gnarled bough knuckles and dieback tufts
after: [amphora-storage-profile]
---

## Goal

The operator's ancient baobab reference shows horizontal arms turning at blunt, fleshy elbows and abruptly breaking into bristly fine shoots. Grow this contrast through local loss of terminal vigour and release of subterminal buds.

## Acceptance Criteria

- **R1** Retain swollen bough nodes, irregular crooks and clustered fine laterals through annual growth. Compare active bough turns, daughter thickness relative to the parent and local shoot clustering against the base [inferred]. Show divergent specimens. No scaffold folds or proximal taper reversals.
- **R2** Prove dormant SHA-256 equality on all 12 shipped presets against 87cd93c2119a8a1d6d13a000039c5e68ef54d5b4. Measure generation cost, check Wasm budgets, run focused core/grow, umbellate, parenchyma and identity tests, both guards, package build, artifact budgets, typecheck, npm tests and the full gate. Keep existing assertions.
- **R3** Pair 1024×1024 RTX 3080 renders of both amphora baobabs and the basitony gallery Mediterranean olive at seeds 1, 7, 13, 42. Capture whole, bare and matched bough details. Walk storage from zero to full at seed 42 [inferred]. Keep raw/{before,after}, PNG-PATHS.txt, JPEG sheets and [results](../evidence/gnarled-bough-knuckles-and-dieback-tufts/RESULT.md).
- **R4** Cross-family SHIP, 14 green GitHub checks, unmerged draft for independent visual inspection.

## Boundaries

No species cases, preset edits, growth caps, renderer changes or synthetic geometry. Model terminal hesitation and replacement, without simulating a drought event or cutting living wood.

## Decision Context

Inspected the reference and master after #263. The annual engine charges trial growth and storage through the section solver. Summer tip growth damps upward reach at the crown ceiling. The apex sink checks terminal hesitation only on order zero. The proposal turns a checked apex and already supports fractional recruitment of laterals. The cambial surface follows real daughter sockets and bends. The olive example has storage 1.2 and sympodial abortion 0.42, so relying exclusively on crown arrest would miss it.

The host approved this initial model for tuning on 17 Dec 2026. Use existing form and wood traits. On living non-stem axes take S = storageParenchyma / (storageParenchyma + 1), A = crown_release_at(tip height), B = smoothstep(0, .45, sympodialAbort). Let D = S × (A + (1 − A) × B) × branch_activity × smoothstep(.04, .23, physiological age) × (1 − smoothstep(.45, .75, physiological age)) × (1 − smoothstep(.12, .55, u)), where u is a stable uniform draw keyed to the segment. Zero elsewhere. The age band favours differentiated scaffold over juvenile leaders and fine twigs. The same key marks the node for future annual allocation.

For bud responses only, attenuate D by (1 − basal reiteration) to protect reiterated trunks. Shorten apex potential by factor 1 − .55D via term_check and turn its successor by .95D radians in the node's keyed azimuth. Advance continuation age toward at least .8 by D. In the existing bud burst, multiply expected release by 1 + 6D, concentrate the start toward .88 of the shortened flush, shorten lateral reach by 1 − .55D and advance lateral age toward at least .85 by D. Apply the same length and release terms to demand and proposals. Keep the normal bud keys, order increment, light competition and carbon solve. In Deposit::gain blend the existing flux and distance weight toward full by D before the 0.9375 rate factor, preserving the parental section and swelling caps. Assess the visible effect and computational cost before accepting these coefficients.

The host approved two refinements after the first two trials. Modulate deposition proportionally as w + k × w × D × (1 − w) to preserve the existing hydraulic focus w when it approaches zero. Use the single-bole olive for the primary geometry checks. Retain the multi-stem olive at basitony 0.70 as a separate control and document its pre-existing low-trunk folds for surface follow-up.

## Tuned coefficients

The chosen age ramp spans 0.09–0.25. The susceptibility draw eases from fully responsive at 0.03 to dormant at 0.08. This concentrates renewal in a few lineages. Terminal length falls by 0.20D, the crook turns by 0.78D radians, and the successor advances toward physiological age 0.68 where younger. Laterals advance toward age 1 with a length reduction of 0.40D and a release multiplier of 1 + 85D. The multiplier acts on the expected fractional recruitment of the short flush before light competition and the carbon solve. The proportional storage coefficient k is 0.01. Initial coefficients and failed observations are recorded above and in the results.

## Digest

[inferred] Reuse terminal hesitation, bud release and deposition. Measure daughter contrast and growth cost.

| Check | Scope |
| --- | --- |
| Form | Three examples, four seeds, walk, no folds or reversals |
| Compatibility | 12 dormant presets, unchanged public parameters |
| Delivery | Reviewed green draft only |
| Host | Approved, including the proportional deposit and olive control |
