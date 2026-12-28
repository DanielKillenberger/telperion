---
id: studio-phone-placement
title: Studio phone placement
after: [studio-on-a-phone-shows-the-tree-first]
---

## Goal

Keep the controls for the cut or obstacle in hand reachable over the tree.

## Acceptance Criteria

- **R1** During placement, the tree controls step back and Edit and Done take taps. The tree controls return when placement ends.
- **R2** In Shape, the cut height and the entire Preview cut, Apply cut and Cancel row can be seen together above “Can’t get the tree you want?”.
- **R3** Check both tools at 375×812, 390×844 and 768×1024 in the browser and add a regression check to the phone layout test.

## Boundaries

Leave the desktop and the cutting and growth rules alone.

## Decision Context

On the live site at 390×844, Mix and Similar received taps on Edit and Done. After setting a height, the feedback link took the centres of all three buttons. Scrolling farther already revealed them, so bring the cut controls into view when Shape opens.

[Browser results](../evidence/studio-phone-placement/INSPECTION.md)

