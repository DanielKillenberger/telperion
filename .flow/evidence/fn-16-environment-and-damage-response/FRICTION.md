# Friction reports: `fn-16-environment-and-damage-response`

## 2026-12-13: a reviewer's sandbox cannot take the queue lock

- **What we were doing:** Running the review rounds, each reviewer a `codex` child in a read-only tree, told to start any command inside `telperion-heavy 8 --threads 2 --`.
- **What slowed progress:** The queue could not open its lock file from the read-only sandbox. All five reviewer turns (three lenses in round 1, then rounds 2 and 3) reported it and reviewed statically. No reviewer ran a test, so the two findings that turned on arithmetic (S8, a sky ray parallel to a wall; S11, a squared normal that underflows) were argued on paper, and the builder ran each red and green by hand.
- **Cost:** About 10 minutes of the builder's time over three rounds, and a review that could not dispute a finding with a run.
- **Remedy:** Let `telperion-heavy` take its lock where a read-only sandbox can write (a path under `$TMPDIR`, or one the reviewer's sandbox is granted), or give the reviewer brief a queue-free command for one named test. Whether the lock's path is a local setup matter or the script's was not checked.
