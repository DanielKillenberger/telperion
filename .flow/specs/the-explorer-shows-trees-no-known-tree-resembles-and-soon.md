---
id: the-explorer-shows-trees-no-known-tree-resembles-and-soon
title: The explorer shows trees no known tree resembles, and soon
---

## Goal

The explorer's trees come from the whole space, not from between the known trees, and a new sheet is there quickly.

Owner, 27 Dec 2026, after the explorer went live: "exploration page is a bit slow" and "I think we're reusing known structures too much in exploration where we take stuff from known trees."

## What is known

- `apps/studio/explore/space.ts`, `candidate`: each of five parts (habit, leaf, bark, root, flower) stands between two known trees of one kin. The whole branching structure is one part, the habit, so every crown is an average of two known crowns. With the legends and the single palm left out, eight known trees feed all of it. Nothing ever lies outside what those eight span.
- The reason written there is that rows drawn one by one hardly ever make a tree. That was not measured against the present generator. Since then 2,937 of 3,000 random points of the whole space were counted and all but one grew (#447); more than half of them were tiny.
- `.flow/evidence/the-studio-leads-to-trees-nobody-has-named/RESULT.md`: the opening sheet stands after 0.4 s. A grown sheet of twelve takes 11.3 s in the middle (7.2 to 16.6) on a Ryzen 9 5950X with an RTX 3080, with four workers, when it is asked for at once. Which part of that is growing, measuring, passing over, building or drawing is unknown.

## Acceptance Criteria

- **R1 (measure likeness):** One number says how near a grown tree's structure is to the nearest known tree, taken from the grown tree and not from its rows: how it forks, how its limbs are ordered and spaced, their angles, how the crown is filled, besides height and width. It is checked by eye on at least 40 pairs. Today's explorer gets its number first.
- **R2 (where trees come from):** At least three ways of choosing a point are measured on the same count of points each: today's; known trees mixed by several at once and carried beyond them; and the causes of the structure (how strongly the leader rules, when and how shoots fork, how limbs are set and turned, what they do with light and weight) each drawn over the range the generator admits, with those that only make sense together drawn together. For each: share that grows, share that stands as a tree, likeness by R1, tiny trees, and seconds of computing per tree worth showing.
- **R3 (the sheet):** With the way chosen, the middle tree of 20 sheets is clearly farther from every known tree than today's, and at most 1 of 12 trees on a sheet reads as a known species in another colour, judged by eye on 10 sheets. Leaves, bark and flowers go beyond the known ones too. Every tree shown stands as a tree; odd is welcome, broken is not.
- **R4 (soon):** The time of a sheet is split into its parts first. Then, on the same computer: the first new tree within 1 s of pressing "Twelve others", all twelve within 4 s in the middle of 20 sheets, pressed at once each time. At phone size with the page's thread slowed four times: the first within 3 s. The page never stands still for more than 0.3 s. Memory stays within what RESULT.md states as built.
- **R5 (links hold):** An address made before this change opens the same tree as before. Claimed trees are untouched.
- **R6 (going on):** "More like this", "Further out" and the moods work from these trees and may use the same wider steps.
- **R7 (owner):** Before the merge the owner sees ten sheets as they are today beside ten new ones, on one page, large.

## Boundaries

- No change to the generator, its rows or their bounds. A point that does not grow or a cause that no row reaches is reported.
- No species, no list of finished structures, no hand-made trees in the sheet's source. Known trees may serve to say how rows go together.
- Pictures made ahead are allowed only as the first sheets of a visit, and only if keeping them right costs a generator change no more than today's three minutes. A sheet is never padded with trees the visitor has seen.
- A tree stays the very tree its open page shows; no cheaper stand-in for a tile that looks different.

## Decision Context

- Host, 27 Dec 2026: the bars of R3 and R4 are the host's, set from the measured state; the owner asked for the direction, not for the numbers.
- STRATEGY.md, "The tree space": every species is a point in one continuous space, and the space is bounded only by crashes and by not being a tree.

## Open Questions

- Which rows must be drawn together so that most points stand. R2 answers it.

## Outcome

27 Dec 2026, measured in `.flow/evidence/the-explorer-shows-trees-no-known-tree-resembles-and-soon/RESULT.md`. R1, R2, R5, R6 and R7 are met. R3 is met but for the count by eye: 4 of 10 sheets have two trees that read as a known kind; the host kept the choice. R4 is met for the first tree and for memory, not for twelve trees in 4 s nor for a page that never stands still over 0.3 s. What is missed goes on in `a-very-large-tree-does-not-stop-the-studio`.

Landed on master in #459 (`fcd436e76`), 27 Dec 2026. The memory reading there is one run of fifteen sheets; a longer one on that master, and with it the page's share of the card's mapping window, is s-2687's.

## Friction

What the builder reported, and what became of each. Those marked "not taken up" have no spec; the host decides whether one is wanted.

- A squashed parent branch made a merge conflict of a clean merge. Solved by hand once; not taken up.
- Drawing the curves of a tree that stores water takes up to ten times its growing. Open spec `a-tree-that-stores-water-is-sampled-once`.
- The shell guard refuses scratch files written by redirection. A local setup matter, no spec.
- Times were taken beside other people's work, so the aim of 4 s could not be judged. Its aim in `a-very-large-tree-does-not-stop-the-studio` asks for a quiet machine.
- Bark colours and leaf shapes shared one sequence of numbers, so a colour moved every leaf. Fixed: colours have their own.
- A scratch page outside the repository needs the workspace's aliases by hand. Not taken up.
- The live browser checks need a site built, a local library prepared and a free port, all by hand. Not taken up.
- Two runs on the card ended at their time limit without a word, and one began before its own check for free memory. The builder's mistakes; a run now should check first and write to a file. Not taken up in the repository's checks.
- The card's mapping window (256 MiB for all processes) was full with several jobs on it and a run lost its device. Not taken up: the browser checks could read its free part before they start.
