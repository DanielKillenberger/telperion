# Result

Paused on 23 December 2026 at the owner's request, because the desktop was overloaded.

`scripts/gate.py` and its tests are written. All 38 tests in `scripts/gate.test.mjs` have passed: 37 in one run, and the last one alone after its expectation was corrected. The gate itself has not completed a run in either half: the first `--no-device` run was stopped by the pause after 279 passing tests.

## Next

1. On a quiet desk, time `telperion-heavy 8 --threads 4 -- python3 scripts/gate.py --no-device` and then `python3 scripts/gate.py --device`, one after the other: both write the same report file.
2. Set `TOTAL` from the first, since the drawing tests have left that run, and check that each part stays at a few minutes (`PARTS` is 12, unmeasured).
3. Put both commands and their times in `AGENTS.md`, "Gates and checked claims", and in `docs/heavy-queue.md`.
4. Gate, review, pull request.

`thinning` and `prefix_lod` keep the drawing half red until the cover of distant crowns is fixed.
