# Friction: a growing forest never copies itself whole

## 26 Dec 2026, 14:05 to 14:55: the card behind other jobs

Every test and measurement of this change needs the card. The narrow tests, a
run of about a minute, waited behind three `--card` jobs of 10 minutes each
that themselves waited for a shared job of 30 minutes; three measurement jobs
waited the same way. Cost: about 50 minutes of waiting so far. What would have
removed it: a shared test of under two minutes passing jobs that have the card
alone while a shared job is still running anyway.

## 26 Dec 2026, 15:15 to 15:58: runs that need the card alone never start

Three measurement jobs with `--card` waited 43 minutes and had not begun: a
worktree ranked first queued one shared 30-minute job after another, so the
card was never free of shared jobs. What would have removed it: a rank that
serves its waiting jobs first but does not start new shared jobs once a job
that needs the card alone has waited longest.

## 26 Dec 2026, 16:46 to 19:00: the drawing half counts the neighbours' load

The drawing half took 2 h 14 min, most of it waiting. Every part but one
passed; two tests in part 10 were refused memory on the card, which other jobs
shared, and the parts used 1,167 processor seconds against 1,020 at a load of
14 to 18. The first half had gone over the same way (1,211 of 1,140, then 844
on the rerun). Cost: one more run of each half. What would have removed it: a
budget counted against the same run's own idle measure, or parts that start
only while the machine's load is low.
