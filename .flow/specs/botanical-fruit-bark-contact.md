---
id: botanical-fruit-bark-contact
title: Keep immature sessile fruit in contact with bark
after: [botanical-fruit-maturation]
---

## Goal

Independent visual review s-1426 vetoed the green Jabuticaba view on
PR #276. The host requested this correction on the same unmerged branch
and will arrange delta review and visual round two.

## Decision Context

At 4bf6e5f32 the green close-up has exactly the same five background
pixels as bare wood at x=442, y=865–869. The ripe view covers them.
The existing seat scales with current radius, while clearance to a
polygonal bark facet does not. Keep the floret on the same bud and allow
a sessile fruit to grow out of a seat sized to the mature ovary. Limit
the new seat to the wood radius and 40% of the nominal mature axial
half-length. Ease it in below the minimum drawable floret scale and the
correction to zero as pedicel plus rachis reaches one current radius.
Keep the prior stalked law and all dormant paths.

## Acceptance Criteria

- V1. Test that the packed green and ripe skins intersect a representative
  flare chord. Re-render the matched views. None of the five native pixels
  may expose the background at either stage.
- V2. Recheck the eleven reference digests, Yoshino controls, dormant
  SPIR-V, Wasm ceiling, both guards and remote CI. No extra draw or
  shader changes. The host retains the draft and handles review.

## Digest

| Surface | Evidence |
| --- | --- |
| Contact | Packed poles and five native pixels at both stages |
| Dormancy | [Branch results](../evidence/botanical-fruit-maturation/RESULT.md) |
