---
id: bark-exfoliation-realism
title: Bark exfoliation realism
after: [multi-age-bark-exfoliation]
---

## Goal

Daniel rejected the first approved implementation’s painted appearance on 17 Dec 2026 and authorised a realism pass on Draft PR #280. Preserve the same seven parameters. Make the exposed surfaces look torn, curled and weathered at close range, with natural colour variation across a bole.

## Acceptance criteria

- Split and fray boundaries along fibres using continuous changes to the existing plate proportions. Show narrow axial strips on Rainbow Eucalyptus, fibrous sheet edges on Paperbark, irregular interlocking scutes on London Plane and transverse peeling on River Birch.
- A dry raised lip turns the light on the older side and casts a narrow contact shadow below it. Retain fibre texture at every age. Keep smooth young tissue distinct from the dry edge. Filter out subpixel breakup and relief. Inspect both seeds, low sun and the mixed forest.
- Keep deterministic rest coordinates, canonical WGSL, generated Unreal HLSL and live UE5.9 proof. Never branch on a species. No new geometry, textures, draws or parameters.
- Compare the same 21 dormant pairs to eaac34859 (11 presets, eight study cases, two Forest cameras), plus any revised study controls. Use the original 5 × 120-frame ABBA protocol after checking for idle GPU. Require nonpositive median change on both scenes. Keep the PR draft, wait for CI and hand review and independent visual QA to the host.

## Decision context

At 39def77ad the narrow rim was multiplied by the linear age difference and could fade before a single pixel resolved its crest. One noise projection smoothed the circumferential boundaries. Fresh tissue lost 58% of its grain contribution. Tie the change in pigment, rim, roughness and fibre breakup to the same exposure field. Keep a smooth transition to the unresolved mean. The studies are material overrides on existing trees.

[Verification and verdict sheets](../evidence/bark-exfoliation-realism/RESULT.md)
