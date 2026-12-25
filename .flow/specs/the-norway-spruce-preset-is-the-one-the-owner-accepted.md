---
id: the-norway-spruce-preset-is-the-one-the-owner-accepted
title: The Norway spruce preset is the one the owner accepted
after: [a-grown-tree-s-leaves-sit-the-way-its-species-says]
---

## Goal

Whoever plants a Norway spruce from the package gets the tree the owner accepted on 25 Dec 2026 ("doesn't have the volume and size of the reference but i'd call it good enough"), at every age a game uses. Today the shipped preset is still the old one. Part of 0.6.0: the first game that uses the package plants mostly spruces (owner, 25 Dec 2026: "include everything we need" for it).

## Acceptance Criteria

- **R1** The rows under `norway-spruce` in `changes.json` on `species/pilot-ten-approved` become the shipped preset, on master with the leaf stack in it. No other preset changes.
- **R2** At 30 and 60 years the tree matches the accepted pictures. Seedlings and young trees of 4, 9 and 25 years, and 40 years, are looked at as well, three seeds each: none looks broken or worse than the old preset. A row that only fails when young is reported before it is changed.
- **R3** Growing time, triangles per detail step and memory, before and after, for the ages of the three.js forest page. A forest of 4,000 is no more than 10 % slower; a miss goes to the host with its cause.
- **R4** Pins, inventories and tests that name the preset are updated with evidence.

## Boundaries

- No new tuning towards the photograph; the known gap in volume and size stays a follow-up.

## Decision Context

- The rows were tuned on an engine with #356 merged, so it lands after it.

## Open Questions

None.
