# What a species costs, measured 23 Dec 2026

Behind the table in `scripts/tree-check/README.md`. Times and tokens are read from the sessions' own logs. "New" tokens are fresh input, cache writes and output; "cached" are cache reads. Subscriptions paid for all of it, so there is no price here.

| Step | Sample | Total | Per species |
|---|---|---|---|
| Facts, Haiku 5.5 | 137 species in 11 sessions of 8 to 15 min, all at once in 16 min | 2.0 h of helper time | 53 s, 18,100 cache writes, 7,400 written, 822,000 cached |
| Measuring and drawing three specimens, RTX 3080 | 13 runs of 5 to 18 trees | six runs with the card nearly free, seven sharing it | 11 to 18 s; 35 to 106 s |
| First judge, Astra 6.3, no photographs | 191 trees in 20 sessions of 29 to 70 s | | 6 s, 8,800 fresh, 110 written, 58,600 cached |
| Second judge, Opus 5.6, no photographs | 129 trees in 13 sessions of 45 to 86 s | | 7 s, 8,600 cache writes, 790 written, 15,000 cached |
| Second judge with photographs | 12 trees a session, the trial before | | about 13,000 new |
| Repair, Opus 5.6 on a MacBook M3 Max | 8 pilot species in one stretch of 2 h 17 min | 1.68 M cache writes, 0.29 M written, 54.7 M cached | 17 min, 246,000 new, 6.8 M cached |
| Tries for one engine gap | 28 tries on seven parameters | 4 min 30 s | per gap, not per species |

The trees include the known good and broken ones mixed in to test the judges.

## The estimate for 190 species

- **Checked once.** Facts 5 M new tokens, about 22 min with eleven helpers. Drawing 190 × 17 s = 54 min. 20 sessions for each judge, three at a time, about 15 min. Judges 1.7 M and 2.5 M. Together about 1.5 h and 9 M.
- **One repair each.** 190 × 17 min = 54 h and 47 M new, 1.3 billion cached. The second check adds about 1 h and 4 M.
- **Half of them.** 27 h and 23 M, the second check about half an hour and 2 M.

## What the numbers do not say

- The repair time holds the search for sources and photographs, the sheets, and one round done again because the photographed trees had another size. It is the first pass of a maker who was writing the recipe at the same time. A later pass may be faster; nobody has measured one.
- A second or third repair of one species is taken to cost as much as the first. Not measured.
- The sorter and the conducting session have not been measured. The first judge has not been measured with photographs, nor either judge with today's rubric.
- The card was shared with other work for seven of the thirteen drawing runs. At 106 s a tree the 54 min become 5.6 h.
- How many species need a repair is left open: that waits for the owner's own judgement of the pilot species.
