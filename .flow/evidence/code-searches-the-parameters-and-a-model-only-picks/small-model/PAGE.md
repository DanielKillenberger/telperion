# Bring one species closer: a small model guides the search, you judge the end

Read this page and nothing else. Never open or print a family file, `metrics.json`, `search.json` or `run.json`. Work in `$WORK`, the folder you are given; run `. ./env.sh` there first in every command.

For each species, one after the other:

1. Read its brief, `NAME.brief.json`: targets, faults and the photographs' names. Look at no picture yet.
2. Start the session and the driver in one command, in the background, with a timeout of 7,200,000 ms:

   ```sh
   cd $WORK && . ./env.sh && $TUNE --root root init NAME --family NAME-start.json --brief NAME.brief.json --metrics-only --short | tail -c 300 && python3 $D/drive.py NAME --rounds 4 --photos PHOTOS 2>&1 | tail -n 1
   ```

   `PHOTOS` is the place of the one photograph in the brief that shows the whole tree most clearly, counted from 0. Give one, never two. The driver takes up to an hour. Do nothing while it runs; you are told when it ends. Do not poll it.
3. Its reply names `sheet`: the photographs, below them the start at every seed, below that the last version at the same seeds. Open that one picture and ask: **is the last version closer to the photograph than the start, on every seed?**
4. Pick it or refuse it: `$TUNE --root root checkout NAME VERSION`, with the version of the reply to pick it, or `0` to keep the start. Write two sentences: what came closer, what is still wrong.

One driver run per species. Do not change the brief, the driver or its settings, and do not search by hand. If a command fails, say what it printed and stop.
