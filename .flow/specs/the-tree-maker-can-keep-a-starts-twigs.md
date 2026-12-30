---
id: the-tree-maker-can-keep-a-starts-twigs
title: The tree maker can keep a start's twigs, and reads a changed start again
after: [an-agent-makes-a-tree-of-a-named-species-in-one-to-five]
---

## Goal

A maker told to do so leaves its start's twigs and leafy shoots as they are. And a start changed while the maker's server runs is used by the next tree, without anybody stopping the server.

Who asked: the host, 29 and 30 Dec 2026, from the hinokis made on those days.

## Acceptance Criteria

- **R1** The solver hardly moves how long a leafy shoot is or how much leaf it bears, just as it treats how twigs carry the leaves: at a quarter of the ease of any other row.
- **R2** With `keep_twigs` no measure moves a twig row or the longest shoot of a year, which a twig's reach is a share of, and an `improve` that names one is refused.
- **R3** The choice survives a dropped connection.
- **R4** A start whose file changes, comes or goes is read again when the next tree is begun. While no file has changed, none is read into a start again. What was measured of a start is used again only for the same tree. A tree under way keeps the starts it began with.

## Boundaries

- Which starts need `keep_twigs` is told to the agent, not guessed.
- It closes no crown.

## Decision Context

- **Why.** The hinoki's crown was too open, and the solver was asked to close it. It can only do that with the rows it may move, so it drew twigs and leafy shoots out: right from afar, strings instead of fans close by. The first reason given for `keep_twigs` was that kept twigs let the crown close. That was wrong. With its twigs kept the crown stays open, because the engine counts a shoot of pressed scales by all its leaf and not by what that leaf covers. That is `a-shoot-s-leaf-counts-for-what-it-covers`; this change only keeps the solver from hiding it.
- **R1 is for every tree, `keep_twigs` for some.** A leafy shoot is what a photograph shows and no measure does. The longest shoot of a year also shapes the limbs, so the solver may move it unless told otherwise.
- **R4 compares the files' bytes** at each `begin`, not their dates. A file half written at that moment counts as no start, and the next `begin` reads it.
- **An agent that is lost.** Whoever takes its tree up goes on with the starts of that moment: they are not kept with the tree. Where every start it came from has gone, it is refused by name.
