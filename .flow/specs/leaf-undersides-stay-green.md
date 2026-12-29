---
id: leaf-undersides-stay-green
title: The tree maker's colour step leaves no side of a green leaf brown or pink
after: [the-fit-gives-no-tree-a-second-leader]
---

## Goal

A tree whose leaves are green, and are green in its photograph, is green on both sides of its leaves after the maker has matched its colours.

## What is known

The second and fourth making of the coast redwood came out pink (29 Dec 2026). The colour step reads the median of the clearly green pixels in our picture and in the photograph, and multiplies both sides of the leaf by what lies between them. The redwood's start has a very dark front and a paler back. The factor for red, up to four at a time, took the back out of green after one round. From then on the picture no longer counted it, and the next rounds drew it on: the back went from 0.039, 0.081, 0.041 to 0.33, 0.14, 0.18.

The step also multiplied the colour a leaf turns as it dies, which no photograph of a green leaf shows. It ran up to 1.0 in red.

Of the 163 trees made so far, both redwoods and one olive have a brown or pink underside with a green front, and about twenty have a dead leaf far brighter than their start's.

## Acceptance Criteria

- **R1** A side of a leaf that is green before the step, where green is wanted, is green after it, over repeated steps: if the factor would take it out of green, it goes to the wanted colour's hue at its new brightness instead, as far as it stays green. The dead leaf's colour stays the start's. `no_side_of_a_green_leaf_is_drawn_past_green` is red without either.
- **R2** Red and golden leaves turn green, and stay red where red is wanted, as before (`red_leaves_turn_green_where_green_is_wanted`).

## Boundaries

- Nothing in the generator or the renderer changes, and a tree whose leaves stay green under the factor is matched as before.
- Trees already made are not touched. The redwood is made again with the series.

## Decision Context

- A fault that several trees share is the tool's and is mended before the next one is made (host, 28 Dec 2026, the series' plan).
