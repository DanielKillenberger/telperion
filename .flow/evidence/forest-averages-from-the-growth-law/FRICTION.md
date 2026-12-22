# Friction

- 22 Dec 2026. Copying the spec from `origin/master` into the branch: the command guard refused `git show <ref>:<path> > <same path>` although the file did not exist here. Cost: 3 minutes. Would have removed it: a guard that looks whether the target exists.
- 22 Dec 2026. Asking where a tree's growth time goes: `perf` is not on this machine, so timers had to be written into the yearly step by hand, behind the `growth-clock` feature. Cost: about 15 minutes. Would have removed it: a phase clock in the grower, or `perf`.
