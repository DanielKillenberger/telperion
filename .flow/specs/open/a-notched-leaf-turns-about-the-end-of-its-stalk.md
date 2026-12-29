---
id: a-notched-leaf-turns-about-the-end-of-its-stalk
title: A notched leaf turns about the end of its stalk
after: [leaves-can-have-a-heart-shaped-base]
---

## Goal

A leaf with a heart-shaped base stays on its stalk when it is drawn. Today the renderer tilts and stretches every leaf about the lowest place of its blade. That was the stalk's end until a blade could grow back past it (`cordation`). With a deep notch the blade now turns about the bottom of its lobes, and the notch slides off the stalk.

Who asked: the host, 29 Dec 2026, from the builder's finding on the heart-shaped base.

## Background, seen on 29 Dec 2026

- At `cordation` 0.3 the notch stands about a twentieth of the leaf's length beside the stalk. It is not visible up to 0.15 on the leaves drawn. Measured real leaves reach 0.17.
- The mesh itself is right.

## Acceptance Criteria

- **R1** At every value of `cordation` from 0 to 0.3 the top of the notch stays on the stalk's end, in the studio, in the forest, in shadows, in three.js and in Unreal. A test measures the distance.
- **R2** A leaf without a notch is drawn as before, to the byte where the test allows it.
- **R3** A picture at 0.3 before and after.

## Boundaries

- The leaf's outline and its row stay as they are.

## Decision Context

- Before 1.0 (host, 29 Dec 2026): people who explore the tree space can reach 0.3.
