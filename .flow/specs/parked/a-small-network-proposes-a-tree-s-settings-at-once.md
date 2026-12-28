---
id: a-small-network-proposes-a-tree-s-settings-at-once
title: "A small network proposes a tree's settings at once"
---

## Goal

The tree maker's solver needs 8 to 16 s for each fit, because it grows trees to learn what a setting does (#469). A small network that has seen many grown trees could propose settings for given measures in milliseconds, also inside a browser. Growing stays the judge: a proposal counts only once the engine has grown and measured it.

Owner, 28 Dec 2026: "can we build a neural net or smth that runs on gpu that returns settings?"

## Acceptance Criteria

- **R1:** A trial before anything is built into a product. Trees are grown at random points of the tree space and round the known trees, with their settings and the measures the maker uses. The cost of making this set, growing and measuring, is stated.
- **R2:** Two small networks are compared on trees neither has seen: one that predicts the measures from the settings, with a search running through it, and one that gives several different sets of settings for wanted measures. For each: how near the grown result comes, and how often it is no sound tree.
- **R3:** Both are compared with today's solver on the same ten species: time, nearness to the sheet's numbers, and a blind look at the pictures.
- **R4:** It is taken further only if it is at least five times as fast at the same nearness, or clearly nearer at the same time. Then: its size, its time in a browser, and how it is trained again after an engine change are measured before it is built in.
- **R5:** What it cannot do is written down: measures say little about bark, leaf shape or character, which the agent's eye still judges.

## Boundaries

- The network never draws or grows a tree and never replaces the engine; it only proposes settings.
- Physiology rows under `/traits/wood/` are never proposed.
- Settings read straight from photographs are a second step and not part of this trial: a network trained on our own pictures meets photographs that look different.
- No paid service and no outside data.

## Decision Context

- Host, 28 Dec 2026: parked until the growth rules of the clear trunks have landed, since every change of growth makes the training set stale. Then the trial goes first, small.
- Known: 1,024 trees of the valley, grown to their fullest year, cost about 143 s of processor time (result of the forest memory work), so a large set is affordable; measuring them is not in that figure.

## Open Questions

- How much the measuring of a tree costs beside its growing.
- How many trees are enough for this many settings is unknown.
