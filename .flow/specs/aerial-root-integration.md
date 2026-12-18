---
id: aerial-root-integration
title: Keep aerial roots distinct from crown shoots in Forest
after: [living-shoot-bark, corolla-rim-and-lip-continuity]
---

## Goal

Integrate [adventitious roots](adventitious-aerial-roots.md) with the released shoot layout and parameter catalogue on `5d306e891`.

## Acceptance Criteria

- **R1** Append adventitiousRooting, aerialPersistence and rootGravitropism on wires 427–429 in order. Preserve the 424 existing entries and the palm collar correction.
- **R2** In mixed trees, preserve round aerial wood and ordinary surface roots in the public wire. Append private links only for shoots. Apply the same distinction to Forest counts, endpoint slopes and emission.
- **R3** Keep the Wasm and Three.js entries within the existing budgets.

## Boundaries

No change to plant development, defaults, presets, packed width or package optimisation. The operator retained prior GPU and visual evidence.

## Decision Context

The host approved interpreting bit 7 with root bit 3 on 18 Dec 2026. Both writers already exclude the other type. The masked values are 8 for surface roots, 136 for aerial roots and 128 for shoots. The host also approved whitespace removal from the embedded bend shader. See the [integration checks](../evidence/aerial-root-integration/RESULT.md).
