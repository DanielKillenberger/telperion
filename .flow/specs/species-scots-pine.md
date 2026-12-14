---
id: species-scots-pine
title: Scots pine
after: [crown-maturation-and-self-pruning, height-bark-maturation-and-shoot-radius, conifer-distance-lod-coverage]
---

## Goal

Give Living Forest a tall, high-crowned Pinus sylvestris for the ridge in living-forest-cinema-goal G3 B2.

## Acceptance Criteria

- **R1** Ship Scots pine as scots-pine, profile scots-pine and ABI 9. Check the catalogue, generated browser data, package size, build and consumer entry points.
- **R2** Compare the juvenile leader and mature spreading crown, bare scaffold, plated base, warm upper bole, blue-green needle pairs and green coverage beyond 200 m. Record any unsupported anatomy in [the result](../evidence/species-scots-pine/RESULT.md).

## Boundaries

One botanical table and its registration. Keep growth and rendering generic. Cite physiology changes.

## Decision Context

The goal assigns the identity and the host retains visual acceptance. The composite shoot builder gives each needle an independent origin. The detail view (`detail.jpg`, kept on the goal branch as the result says) confirms separate origins. True two-needle fascicles require a shared attachment the current builder lacks.

## Digest

No inferred scope. Ship and check one pine through the shared pipeline. The host judges any anatomy gap.

## Shipped to master (14 Dec 2026)

Extracted from `goal/living-forest-cinema` at `aef270243` (PR #226, closed unmerged). The goal spec `living-forest-cinema-goal` and its `/world` app, which plants this tree in a forest, stay on that branch.
