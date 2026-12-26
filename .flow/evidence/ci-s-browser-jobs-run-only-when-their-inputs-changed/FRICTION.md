# Friction

- 26 Dec 2026: each proof of a change to the browser jobs in CI waits for the browser jobs themselves. The run of the first pull request's last code took 53 minutes, 43 of them for `three-newest` alone. What removes it: R4, the jobs in parts.
- 26 Dec 2026: a file trace of `test:three` with `strace` runs well over an hour on a runner, against about 35 minutes without it, and nothing shows until the command ends. What would have removed it: a trace that prints each new file as it is opened.
