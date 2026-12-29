---
id: a-pine-s-finest-steps-hold-back-as-much-sun-as-the-tree
title: A pine's finest steps hold back as much sun as the tree
after: [a-step-s-needles-are-as-bright-as-the-tree-s-from-both]
---

## Goal

A Scots pine keeps its brightness against the sun as its steps get finer, from groups of 0.28 m down to 0.07 m.

## What is known

Pine of 40 years, share of the tree's own brightness with the sun ahead, 29 Dec 2026, RTX 3080:

| Step | 0.28 m | 0.20 m | 0.14 m | 0.10 m | 0.07 m |
|---|---|---|---|---|---|
| Release check, WebGPU, one tree | 1.054 | 1.078 | 1.070 | **1.112** | 1.095 |
| Release check, WebGL, one tree | 1.028 | 1.057 | 1.055 | 1.098 | 1.087 |
| Direct sun alone, on the processor | 0.999 | 1.038 | 1.052 | 1.064 | 1.059 |

- Three trees read 1.107, 1.114 and 1.104 at 0.10 m under WebGPU. The bound is 1.10, so the release check was red there until this one step was allowed 1.12 (Decision Context). GitHub's tests and `gate.py` do not grow this tree.
- Before `a-step-s-needles-are-as-bright-as-the-tree-s-from-both` the same step read 0.98, and rose from 0.28 m on by about as much. The dark steps hid it.
- The third row is `in_the_sun` of `steps/tests/sun.rs` asked of this tree with `finest` at 0.07. It knows no gloss, no tint and no renderer, so most of the rise is direct sun that passes between a step's own pieces.
- It appears where a group is about as small as the shadow map's bias of 5 cm. Without a bias the same reading falls with finer steps, from 1.24 at 0.28 m to 0.79 at 0.07 m.
- With the bias along the sun in place of along each piece's normal the rise is the same (1.02 to 1.08), so the way the pieces face is not its main cause.
- Not known: why the pieces of a fine step let some 6 % too much sun through.

## Acceptance Criteria

- **R1:** The cause is shown by a run before anything is changed.
- **R2:** The pine's steps from 0.28 to 0.07 m are within 10 % of the tree against the sun with both renderers, the mean of three trees.
- **R3:** The steps of spruce, oak and birch stay within their bounds, and no limit is added.

## Boundaries

- One rule for every tree. No number chosen to pull this step under its bound.

## Decision Context

- 29 Dec 2026, host: no limit hides it, and the red step is named in the pull request that found it. Replaced the same day by the next line.
- 29 Dec 2026, owner: "Yes, allow 12 % for this one step". The release check lets the pine of 40 years be up to 1.12 of the tree against the sun in its 0.10 m step, under WebGPU alone. R2 stays at 10 %: the cure is still wanted, and it takes that entry out again.

## Open Questions

None.
