# Friction

- 29 Dec 2026, running `scripts/gate.py` on the MacBook: 13 of the drawing tests cannot pass on its graphics card, on the starting commit as on this branch (last-digit equality, bark and leaf pixels, one time-out at 120 s). It cost about 25 minutes to run and to compare with the start. A list of the tests that need the other card, or a run there first, would have removed it.
- 29 Dec 2026, waiting for long runs: a message from the parent session stops a child's background jobs once its turn has ended, so two gate runs and a build were cut off. About 5 minutes. Waiting within the turn avoids it.
