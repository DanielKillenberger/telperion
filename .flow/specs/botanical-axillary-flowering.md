---
id: botanical-axillary-flowering
title: Continuous Botanical Flowering & Axillary Verticillaster Seating
after: [corolla-rim-and-lip-continuity]
---

## Goal

Let a natural shoot flower at the tip or carry clusters in its leaf axils. In rosemary the clusters face one another across the shoot and form a false whorl (verticillaster).

## Acceptance Criteria

- R1. Accept flowering and axillaryShare under /bloom, each from zero to one, default zero. Reject invalid inputs by name. Natural flowering works with supernatural disabled. Enabled explicit flowering ages retain precedence, even at zero. Blend to explicit ages from the natural share.
- R2. Transfer flowering from the shoot tip to distal leaf stations by degree. Follow alternate or opposite leaves, retain seasonal development, rest on the ground and use the same sites for field and geometry. Leaf fall must leave buds in place. A field-only request on a handed tree without carried leaves emits only the field.
- R3. Curve the upper hood and exposed stamens by fusion and bilateral symmetry together. Check the existing corolla regressions and the radial limit.
- R4. Match all twelve dormant preset outputs byte for byte. Keep Wasm growth under 2,500 bytes and all current ceilings. Supply RTX 3080 rosemary, Yoshino, forsythia and jasmine studies for independent inspection.
- R5. Show both parameters under Studio Flowers, fill missing values when opening older records and report the effective flowering share in MCP.

## Boundaries

Keep presets, legacy age slots, renderer, Three.js and unrelated canopy rows intact. Leave the cleanup spec parked.

## Decision Context

On e33c4a721 the grower already marks flowering shoots. The carried foliage packer resolves leaf positions later. Reuse those stations and the existing bud and floret calculations. Both inputs are propensities on seed-dependent shoots. The host approved wires 433 (Grow) and 434 (Expand) and this approach on 18 Dec 2026. Main Codex Astra 6.3 builds by operator request. Piniburger Gemini 4 Neon reviews.

The host approved the Studio and MCP changes. Five parallel builds share the GPU and the local queue. The host directed focused checks here and deferred the full local gate to integration.

On 18 Dec the host approved the three review fixes. Each regression test failed on 07b6ce019 before the changes. The legacy age walk now starts from natural flowering, leaf shedding no longer decides bud fate and only carried crowns need axil preparation.

[Evidence](../evidence/botanical-axillary-flowering/RESULT.md)

## Digest

| In | Preserved | Open |
|---|---|---|
| Natural initiation, axils and bilateral curvature | Legacy ages, twelve default trees and renderer | Independent visual QA by host |
