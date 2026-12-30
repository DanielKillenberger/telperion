30 Dec 2026. The guard rejected a shell redirect with a variable path while writing the spec. A literal new path worked. Cost under one minute.

30 Dec 2026. A native image check waited over a minute behind a drawing gate. Compile a named test first, then run its executable under the lock so later changes cannot trigger compilation inside the lock.

30 Dec 2026. The drawing gate held the card for over seven minutes, followed by another rendering job. Saved each built browser and native test executable together before continuing. This lets a card turn run just the already built checks in sequence. Waiting cost about six minutes for the first pass before separating it from the builds.

30 Dec 2026. Checking the comparison layout with a lock held by a terminal read left that read stopped by the terminal. Released the holder after about 85 seconds in total, within its timeout. Use a timed file signal instead of terminal input for browser checks.
