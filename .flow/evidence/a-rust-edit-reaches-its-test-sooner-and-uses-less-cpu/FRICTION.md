- 31 Dec 2026. Waiting for an uncontended CPU window after the provisional
  build. One minute elapsed so far, used for the measurement script and docs.
  A prearranged quiet start time would reduce idle time on this shared host.
  At handoff about five minutes had passed. The prepared copies are idle.
- 31 Dec 2026. Two consecutive swap-out samples (2 and 25 pages) interrupted
  the second ci edit after 24 seconds. Memory PSI avg10 stayed at zero.
  Rechecking the host and restarting cost about 40 seconds including lost
  work. Agree on what constitutes sustained swap-out before the next run.
  The second attempt also stopped after 60 seconds as memory PSI avg10
  rose to 0.18. Requested more quiet time for the lost work.
