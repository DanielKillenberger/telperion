# Friction

- 22 Dec 2026. Copying the spec from `origin/master` into the branch: the command guard refused `git show <ref>:<path> > <same path>` although the file did not exist here. Cost: 3 minutes. Would have removed it: a guard that looks whether the target exists.
- 22 Dec 2026. Asking where a tree's growth time goes: `perf` is not on this machine, so timers had to be written into the yearly step by hand, behind the `growth-clock` feature. Cost: about 15 minutes. Would have removed it: a phase clock in the grower, or `perf`.

## 22 Dec 2026, 20:20: two checks that could pass without checking

A failed build left the old example in `target/`, and the run after it printed the old numbers; and
the byte comparison hashed two empty outputs as "same" when a preset name was wrong. Cost: one
10-minute run and one rerun of the comparison. Removed by: scripts that stop when a build or either
side of a comparison fails (done in the scratch scripts).

## 22 Dec 2026, 21:10: waiting for room on the shared desk

`telperion-heavy 8` waited for memory several times between 20:11 and 21:05, about 20 minutes in
all, for jobs that later ran inside a 4 GB cap. Asking for 4 or 2 GB started sooner. Would have removed it: a
stated claim per kind of job (a build, an example), so nobody asks for 8 GB by habit.
