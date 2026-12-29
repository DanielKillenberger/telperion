---
id: a-single-leaf-seen-close-keeps-its-stalk
title: A single leaf seen close keeps its stalk
---

## Goal

A leaf looked at from close by is drawn with its stalk. Today a single leaf can lose it, because the choice of its level of detail weighs only the blade. The unchanged engine does it with the London plane's leaf.

Who asked: the host, 29 Dec 2026, from the builder's finding on the heart-shaped base.

## Acceptance Criteria

- **R1** The repro is run first: a test shows the plane's leaf without its stalk at the distance where it is lost, on master.
- **R2** The stalk is drawn as long as it is wider than the renderer's own bound for thin wood, and goes by degree.
- **R3** Frame time and triangles of the shipped trees are measured before and after; no picture at the supported views gets slower by more than 2 %.

## Boundaries

- No new level of detail and no exception for a species.
