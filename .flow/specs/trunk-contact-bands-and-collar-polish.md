---
id: trunk-contact-bands-and-collar-polish
title: Trunk Contact Band Cleanup, Vascular Collar Polish & Localized Collar Preparation
after: [seamless-branch-junction-fillets, cambial-burls-and-compression-wrinkles]
---

## Goal

Carry the vascular grooves through structural forks without rectangular contact shadows. Reduce the cost of finding the parent wall without moving the attachment. Daniel requested this follow-up on 17 December 2026.

## Decision Context

Base ef5b4b354bfa447c65d2adec3ecde5723e069591 on omarchy. See the [RTX 3080 reproduction](../evidence/trunk-contact-bands-and-collar-polish/RESULT.md). Both legends reproduce. The distant Madagascar 07 trunk on this base is unchanged when socket shading is removed. The #266 and #268 gallery specimens differ. The mature storage mask in #268 already limits this term. The cause of any remaining Madagascar shading is unconfirmed.

Hero wood.wgsl and forest_wood.wgsl call bark.wgsl's minimum principal curvature estimator. Per-triangle differences of interpolated normals can give an entire strip a negative principal curvature. Radius scaling, saturation and using the result for both shade and runoff make those strips conspicuous. On the child, normal blending reaches up to .90r while the five-bit chart weight fades over .04–.78r. The parent itself has zero chart weight. Applying 1 − .90w to the child alone therefore changes the tone across an otherwise continuous wall.

In vascular.rs the inherited profile and its angular derivative already pass through the periodic Hermite samples in curve/fillet.rs. Axial share stays constant through .45r and fades with zero endpoint slopes to 2.25r. The diagnostic clears the hard channel boundary without changing that profile or the weld. Preserve those paths. No new organ, growth rule, seed dependence or parameter is needed.

### Host approval, 17 December 2026

1. Use the existing interpolated parent chart share w as evidence of a structural junction. For c = clamp(−r κmin, 0, 1), evaluate contact as c × smoothstep(0, .18, w) × (1 − .90w) in both skin functions, retaining the existing height and maturity factors and ground contact. This preserves the prior response at supported concave collars above .18, rejects remote quad curvature, and eases through the edge of chart support. Apply the same term to runoff and occlusion. Risk to check explicitly is losing shade in real sockets where no chart is present. Compare the oak socket and named forks with the disabled control. Reject if their cavity disappears or a new strip forms on the skirt.
2. For each prepared parent use consecutive blocks of eight spans with inclusive endpoint bounding boxes, constructed once per reused parent. Seed the best distance from the span partitioned at the child cap. Visit its block first, then test every other block against squared distance to its box. Skip only on strict excess with floating-point slack (64 × f64 epsilon × squared maximum absolute coordinate scale, floored at unit scale). Retain the old projection arithmetic and choose lower span index on equal distance. Keep the three station refinements unchanged. Small runs scan directly. This has no locality assumption on folded runs.

## Acceptance Criteria

- R1. Remove straight horizontal and vertical bands on both legends and fluted/storage controls. Preserve genuine crotch occlusion and continuous trunk-to-branch channels on both legends, especially Telperion left bare. [inferred] Treat distant Madagascar as a preservation test where the base already lacks the defect.
- R2. Keep exact nearest spans and fillet words across curved, doubled-back, tied and degenerate spans. Compare against exhaustive projection and count actual span tests. Report paired mesh::drawn medians and spread on both legends, beech, musclewood, oak and both baobabs.
- R3. No new parameters, attributes, bindings or dispatches. ForestTreeGpu stays 176 B. Keep all 12 preset builds clean. [inferred] Compare geometry bytes on all 12 and inspect stills for regressions, allowing intentional contact shading differences.
- R4. Hero and eight-tree Forest GPU medians each at or below baseline. [inferred] Run vascular_timing on RTX 3080 at 1024², five warmed runs per binary in ABBA ABBA AB order, 120 timed frames per run. Use the same order for CPU pairs. Publish all samples, spread and noise.
- R5. Pair 1024² clay and bare left/right, whole and distant gallery views on the requested six families at identical cameras. Store local raw/{before,after} and raw/PNG-PATHS.txt, inspect paired sheets and summarize in RESULT.md. Retain the existing socket_cavity sun and sky assertions, geometry checks and streaming tests. Verify live Studio and Forest, guards, full gate, Main Claude Fable 5.2 SHIP and 14/14 GitHub checks. Leave the Draft PR unmerged for independent visual QA.

## Boundaries

Main Codex Astra builds by operator choice. No separate security review for this geometry and shader change. No preset edits, added passes, global cavity disable, or change to growth, wind or topology.

## Decision and proof digest

[inferred] Keep distant Madagascar as a preservation control and compare all 12 presets for matching geometry and visual quality. The host approved these interpretations on 17 December. Restrict contact to supported junctions, use one continuous station mask for both charts, and use conservative pruning around the socket. [Measurements and pictures](../evidence/trunk-contact-bands-and-collar-polish/RESULT.md) cover R1–R4 and the camera and browser checks in R5. Independent visual QA follows on the unmerged draft.

## Friction

Finish GPU measurement before starting the full gate to avoid interrupting a stale build. Review the numeric site inventory with the first narrow guard. This host needed the installed headless shell for live Studio. These are verification sequencing and local setup notes.

## Owner steering, 17 December 2026

Daniel flagged the curving silver branch behind the main collar in Telperion left bare. Its raised ribbon follows each bend too closely. The approved scope now includes softening secondary branch relief, preserving the bold trunk and heavy bases. This intentionally changes the two fluted legends and the musclewood control. It supersedes R3's inferred geometry equality on all 12 and the earlier proposal to preserve every vascular profile.

- R6. Broaden and weaken existing non-trunk strand records smoothly by bearer radius at each outlet. Use the existing packed strength and concentration in CPU, Hero and Forest. Retain the inherited parent signal at the weld and its existing fade. No extra GPU work or change to growth. Compare the full-resolution lower-right background crop at identical cameras.
- R7. Verify exact geometry equality for the 10 unfluted catalogue presets. On the revised geometry compare serialized fillets between indexed and exhaustive preparation across the gallery, including both legends, and retain the folded-run oracle.

### Host revision after review, 17 December 2026

The first-round support mask left straight-sided contact within the lower collar. The host approved dropping per-triangle curvature from contact and tuning a mask from existing chart stations. This supersedes item 1 of the original approval. Use c = smoothstep(−2, −0.25, (sParent − sChild + 4 max(R − 1.65r, 0)) / max(r, 0.0001)), with bearer radius R and child radius r. The radius correction shifts the transition on thin laterals that must traverse the bearer before emerging. Keep the same share envelope. Retain the grounding, runoff and maturity terms. Compare the supported oak camera and an unfilleted lateral against disabled contact. Inspect the previously isolated strip from both sides using controls matched to the revised relief.
