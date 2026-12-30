---
id: each-shoot-keeps-its-own-shut-buds
title: "Each shoot keeps its own shut buds"
after: side-buds-open-by-degree
---

## Goal

Two shoots of one conifer do not leave the same side buds shut. Today they do: `sideBudBreak` sets how many of a shoot's side buds open, and which ones open follows a fixed order, because a tree draws one shoot many times. On a hinoki, where all buds open, there is nothing to see. On a sugi, where few do, the ropes repeat at arm's length.

Who asked: the host, 29 and 30 Dec 2026, as a good later step to `side-buds-open-by-degree`.

## Two ways, and what each would cost

Neither is built or timed. What follows is read from the code.

1. **A few shoots instead of one.** The tree builds K shoots from K draws of the bud order, and each place picks one by its own key. Cost: K times the shoot's mesh and levels in memory and in every exported file, and up to K draw calls where there is one now, in our renderer, three.js and Unreal alike. The hand-fitted red cedar's shoot had 15,968 triangles at its finest level before this row and has fewer with it. Growing costs nothing more.
2. **One shoot with every bud open, and each place hides its own.** Each vertex carries the number of its side branch, and the shader folds away the branches that place keeps shut. Cost: one number more per vertex, a shader change in every renderer, and all triangles of the full shoot are still worked on, so a sugi loses what its shut buds save today. The leaf a place bears must then follow what it shows.

The first is the simpler one and changes no shader. Four shoots would probably do; that is a guess.

## Acceptance Criteria

- **R1** Two neighbouring shoots of a sugi at 1 m show different open buds, beside a photograph.
- **R2** The share of open buds over the tree stays what `sideBudBreak` says, and so does the tree's leaf.
- **R3** Every bud still opens by degree as the row moves; none jumps.
- **R4** A tree with all buds open stays as it is, to the byte, and costs nothing more.
- **R5** Memory, file size and frame time of a sugi at 1 m, 6 m and 40 m are told before and after.

## Open Questions

- Whether the repeat is seen at all once the shoots stand at their own angles. Look at the finished sugi first.
