---
id: evergreen-apex-coverage
title: Retain the profile of bare evergreen shoot tips
after: [evergreen-shoot-tips]
---

## Goal

Address V1 from independent visual review of PR #292. Bare terminal wood must keep a rounded end when sprays miss the apex.

## Acceptance Criteria

- R1. Retain solved radii on bare and shed shoots and taper covered growing tips. Use actual carried slot fit and retention before display thinning, and retained stations on twig runs.
- R2. Confirm rounded ends near (516, 770) and (448, 832) in both 1024 px rosemary tip views. Recheck the single-blade gallery.
- R3. Keep neutral outputs identical for all 12 presets, Wasm below 1,322,571 B, and field-only carried requests free of element construction.

## Decision Context

On d5f176ef4 the two marked positions in Hero and Forest show black points. The focused owner audit found 228 bare terminals with modified radii at full seasonal retention. On 18 Dec the host approved a coverage-only pass over the packer's own full-density slots for active geometry requests. A field-only or geometry-disabled build keeps the solved wood. No new parameter or shader path.

[Evidence](../evidence/evergreen-apex-coverage/RESULT.md)
