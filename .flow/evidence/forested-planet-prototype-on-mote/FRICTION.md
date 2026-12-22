# Friction

- 2026-12-22 16:39 to 17:03: first run waited 24 minutes on `/tmp/telperion-quiet`. Agreed rule, no fix needed; work that needs no build filled part of it.
- 2026-12-22 17:12 to 18:31: the renderer could not serve as truth for brightness (least twig width, one shadow map for the stand). About 80 minutes went into finding that out. A 5-second CPU ray tracer settled it. A reference tracer in the repository would remove this for the next look question.
- 2026-12-22 18:09 to 18:59: a parent instruction (GPU lock at most 2 minutes) was read 50 minutes late because the inbox was not checked between runs. Three runs held the lock for about 5 to 7 minutes each. Fix: check the inbox before every GPU run.
- 2026-12-22 18:22 to 18:47: one hectare view takes the renderer about 5 minutes at 3 mm samples, against 3 to 48 seconds in the tracer.
