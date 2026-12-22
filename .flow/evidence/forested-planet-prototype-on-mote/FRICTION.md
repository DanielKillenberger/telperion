# Friction

- 2026-12-22 16:39 to 17:03: first run waited 24 minutes on `/tmp/telperion-quiet`. Agreed rule, no fix needed; work that needs no build filled part of it.
- 2026-12-22 17:12 to 18:31: the renderer could not serve as truth for brightness (least twig width, one shadow map for the stand). About 80 minutes went into finding that out. A 5-second CPU ray tracer settled it. A reference tracer in the repository would remove this for the next look question.
- 2026-12-22 18:09 to 18:59: a parent instruction (GPU lock at most 2 minutes) was read 50 minutes late because the inbox was not checked between runs. Three runs held the lock for about 5 to 7 minutes each. Fix: check the inbox before every GPU run.
- 2026-12-22 18:22 to 18:47: one hectare view takes the renderer about 5 minutes at 3 mm samples, against 3 to 48 seconds in the tracer.

R3, 22 Dec 2026 (times from the runs' own logs):

- 20:25 to 21:15: `telperion-heavy` had no room for 8 GB in 14 of 26 starts, because other sessions held the memory. Waits of 30 to 241 s, about 20 minutes in all, for runs of 5 to 140 s; nearly 2 of the 20 were for the GPU lock. A smaller declared size may help: what a headless run really needs was not measured.
- The MergeFoundry browser has no WebGPU adapter (four of four tries). Headless Chrome was used, so the owner could not watch live.
- Other programs held 2.3 GB of the card and mote ran out of memory once (34 s lost). Fixed by a smaller ground store, `?room=0.6`.
- 20:29 to 20:35: mote lets a visitor down to the ground by walking, and my scenes did not switch that off. The eye sank from 45 m to the ground while it was measured. Two shimmer runs (64 s and 95 s) were wrong and earlier pictures were taken lower than their names say. Found because a "settled" picture did not repeat; all numbers in RESULT.md were taken after the fix.
- WGSL mistakes only show in a run on the card (four runs of 5 to 8 s, each behind the queue). A check of the shaders without a card would remove them.
- The hectare was exported four times at 114 to 154 s, because the format changed. A stand of four trees was enough for all but the last; it should have been used from the start.
- One shimmer run held the card 140 s, over the two minutes agreed. It was split afterwards.

Round 2 of R3, 22 Dec 2026:

- Waits: single runs of 8 to 105 s waited up to 423 s at 8 GB asked, and 35 to 220 s after the change to 3 GB, now mostly for the card. `run.sh` prints both times.
- One shimmer run held the card 153 s and one 122 s, over the two minutes agreed: a reference of 192 samples for each of 8 places. 128 samples and one distance a run stay under it.
- 22:26: I edited a source file while a run was using the page server. The page reloaded and the run was lost (37 s on the card). Fix: no edits under `src/` while a run is queued or going.
- 22:58: two runs were chained in one command. The parent's message to stop using the card came in between, and the second (74 s) still ran. Fix: one run a command, and the inbox before each.
- The first reference pictures were wrong twice: the draw lists overflowed and lost the wood, then leaves reached outside their own outline under four samples a pixel (11 % darker). About 25 minutes. Found by comparing the reference's light with the plain picture's; that check now comes first.
- The old sparkle measure compared with a settled picture that sparkles itself. Its numbers are too high by an unknown amount. A picture of many samples should have been the reference from the start.
- The fault that let snow shine through changing trees was in every "as drawn" number until the end. Averages did not show it, one enlarged picture did. The clip was recorded before I enlarged a still.
- 22:36: `/tmp` (memory) was at its limit for this user: 15 GB there belong to another job's `pytest-of-daniel`. Two commands failed. My browser profiles, up to 0.7 GB each, now go to the clone's ignored `scratch/tmp`.
- WGSL is now compiled without the card in under a second (`scripts/shaders.ts` in the clone), which removes the entry above about it.

Round 2 on the Mac, 22 Dec 2026:

- 23:14 to 23:17: the exported hectare did not fit the Mac's ground, so the forest hung in the air. Measuring, building the exporter and growing again took about 4 minutes. Settling each foot on the running card's ground would remove it.
- `scripts/sharp.py` in the clone reads whole metres only; a distance of 99.7 stopped it after a 49 s run. The pictures were renamed.

R4 on the Mac, 22 and 23 Dec 2026:

- 00:05: the exporter gave each species one bark colour, copied from the tracer's plain material of R1. Three rounds of pictures carried white birch twigs before a species with two barks (pine) made it plain. All sums had to be written again (3 minutes). A comparison of each species with Telperion's own still, the day it is first exported, would have shown it.
- 00:12: the first picture of a run may be taken from a wrong place: the page lifts the eye while the ground under it is still coarse. One picture was judged from 35 m too high. `walk-shots.js` now says how far the eye was moved and puts it back.
- 00:14 to 00:17: a run ends after 170 s and saves nothing. Measuring 520 m of ground takes 8 minutes, so the first 3 were lost. It now goes in four parts.
- 00:18: stopping a run with `pkill` leaves its headless Chrome alive. Two were still running; they had to be ended by their profile folder.
