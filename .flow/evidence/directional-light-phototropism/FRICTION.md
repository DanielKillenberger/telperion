# Friction: directional-light-phototropism

## 2026-12-13, design: the brief did not know `gap`

Doing: the first-principles design, from a brief that said shoots steer
only by the light gradient. Hindered by: `ExternalCanopy::gap` already
pushes a shoot away from a spheroid neighbour, so on master the side-lit
beech already leaned and the fault showed only on fn-16's solids. Cost:
about 40 minutes and two measured sweeps (replace `gap`, keep `gap`) to find
that the new signal cannot replace it for same-height peers. Would have
removed it: the brief naming `sinks.rs`'s `grad_light` sum, which lists all
three terms in eight lines.

## 2026-12-13, measuring master: the command guard

Doing: reading master's numbers by checking three files out of
`origin/master` over a committed tree. Hindered by: the desk's command
guard refuses `git checkout <ref> -- <path>` and a redirect to a path held
in a variable. Cost: about 10 minutes, and a scratch worktree of master
(`/tmp/tlp-dlp-base`) with its own build. Would have removed it: nothing in
the repository; a local setup matter, reported and not specced.

## 2026-12-13, measuring: `bc` and `/usr/bin/time` are not installed

Doing: timing the eight presets' digests and the 200-year oak's peak
memory. Hindered by: both tools missing; each run failed once. Cost: about
5 minutes. Would have removed it: nothing in the repository; local setup.

## 2026-12-13, stills: the render crate in a scratch merge

Doing: the owner's alcove needs fn-16's solids, so its stills come from a
scratch merge of this branch with fn-16 in `/tmp/tlp-dlp-fn16`. Hindered
by: that worktree builds `telperion-render` from nothing. Cost: over 10
minutes of build for six panels. Would have removed it: fn-16 on master, or
a still tool that takes a growth session's surroundings on master.
