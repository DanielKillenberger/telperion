---
id: a-frond-among-shoots-is-drawn-with-its-own-leaflets
title: A frond among shoots is drawn with its own leaflets
after: [every-leaf-a-conifer-grows-is-drawn]
---

# A frond among shoots is drawn with its own leaflets

## Goal

A tree whose twigs bear leafy shoots and some of whose apices stand a frond draws that frond with the leaflets its rows state. Today it holds the right amount of leaf, but in too many and too small blades.

## What is known

- A tree has one leaf element. Where the twigs bear shoots (`cauline` above zero and `rosetteFronds` below one) that element is a shoot of several blades, and a frond's leaflet is placed as one such shoot, sized to hold one leaflet's leaf (`pipeline/drawn.rs`, `tests::a_frond_among_shoots_holds_its_own_leaf`).
- Found by three reviewers on 28 Dec 2026, by reading: at `rosetteFronds` 0.5 and five leaflets on a rachis, the shoot is a leaf of three leaflets, so the frond shows fifteen small blades and not five.
- No shipped tree and no tree of the library stands there. Only a walk between a crown of shoots and a crown of fronds passes through it. Before `every-leaf-a-conifer-grows-is-drawn` a trace of fronds placed every leaf of the tree alone, up to 68 times the placements.
- Fronds on twigs that bear nothing keep their own element, joined or apart.
- The host declined it for that spec (28 Dec 2026): a second element per tree reaches the leaf plan, the wire format, the native and browser renderers, the steps and the exports.

## Acceptance Criteria

- **R1:** A frond among shoots draws as many blades as its rows state, each at its own size, at `rosetteFronds` 0.25, 0.5 and 0.75, apart and joined. [inferred]
- **R2:** The leaf drawn stays within 98 to 102 % of the leaf carried, and a millionth of the way towards fronds moves the placements by less than a hundredth. [inferred]
- **R3:** Every tree that stands no frond beside a shoot is unchanged byte for byte. [inferred]

## Boundaries

- No cap, no species branch and no new parameter.

## Decision Context

Not decided: whether the second element is a second leaf store of the tree, or a mark on each placement that says which of two elements it draws.
