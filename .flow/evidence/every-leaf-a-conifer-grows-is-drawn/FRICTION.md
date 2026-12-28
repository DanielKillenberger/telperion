# Friction

- **28 Dec 2026, shell guard.** Copying a probe into a scratch directory outside the worktree with a heredoc or a `>` was refused, about six times; so was a heredoc of Rust text with backticks. Cost: 1–2 minutes each. The file tools do the same work. Would have helped: a line in the dispatch brief that scratch files outside a worktree are written with the file tools.
- **28 Dec 2026, a trial longer than two minutes.** The first sweep of 31 trees ran past the command limit and was run again in two halves. Cost: 3 minutes. Would have helped: `leaf_drawn` with its threads from the start.
- **28 Dec 2026, waiting for the card.** The pictures the host asked for waited behind another checkout's `scripts/gate.py`, which holds the card's lock for its whole run, the compile included. Cost: more than 5 minutes before the first picture. Would have helped: the gate taking the lock only once its tests are built.
- **28 Dec 2026, waiting for the card again.** Two turns of pictures waited 14 and more than 25 minutes behind eight other holders. One of them, a picture script with one hold per tree, ran into its background limit of 30 minutes. Cost: about 40 minutes until the pictures stood; one hold of 100 seconds then drew them all. Would have helped: every picture still wanted in one script and one hold, from the start.
- **28 Dec 2026, a gate red on its base.** Ten of twelve failures in `scripts/gate.py` were the base's. Telling them apart took a second build of the drawing tests and 8 minutes. Would have helped: the base branch naming the tests it knows to be red.

## 28 Dec 2026, joining a base that moved four times

The base got four new heads in three hours, and each one cost a build of 2 to 4 minutes, a core suite and new counts. A drawing check of 24 s waited up to 11 minutes for the card, and at a load of 80 to 105 three sound tests passed their 120 s. Cost: about an hour. What would have removed it: one worker who joins, once the branches before it are on master, and a card lock that shows its queue.

## 28 Dec 2026, three suites nobody named were red on GitHub

The browser bindings, the studio's tree space walk and the Three.js steps all read a grown tree's leaves, and none is in the gate or was run before the draft. A log cannot be read until the whole run ends, 16 minutes. Cost: about 40 minutes. Would have helped: the draft opened before the first review, or a line in AGENTS.md that names these three for a change to leaves.
