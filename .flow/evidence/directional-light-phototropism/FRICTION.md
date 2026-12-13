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

## 2026-12-13, gate: no `node_modules` in a fresh worktree

Doing: the first full gate. Hindered by: the delegation worktree had no
`node_modules`, so the package check stopped at `tsc: command not found`
after the build. Cost: one gate start, about 6 minutes with `npm ci`. Would
have removed it: `gate.py` checking for `node_modules` before it builds, as
it checks nextest's version first.

## 2026-12-13, gate and stills: the GPU was held by another job

Doing: the full gate and the alcove stills. Hindered by: another job of the
owner's held 9.4 to 9.6 of the card's 10 GB all afternoon. `telperion-heavy
--gpu` waited without a word until stopped, and the gate, which asks for no
GPU room, ran `rust-render` into 126 device refusals ("Not enough memory
left"). Cost: about 25 minutes of waiting and one gate run whose render
suite proves nothing. Would have removed it: the gate asking the queue for
GPU room before `rust-render`, and the queue printing what holds the card
while it waits.

## 2026-12-13, gate: the card was taken again mid-run

Doing: the third full gate, started when the other job left the card.
Hindered by: that job came back while the test run was going, and 48 render
tests stopped with "Parent device is lost". Cost: one more gate start, about
10 minutes. Would have removed it: as the entry above, the gate holding GPU
room through the queue for the length of `rust-render`.

## 2026-12-13, review: the cast was built beside fn-16's, not under it

Doing: the first build, which cast the side rays in a loop of its own and
made the merged build stop until fn-16's solids were added to it by hand.
Hindered by: the owner's "merges cleanly in either order", which the
reviewer held against it over two rounds (S2). Its second answer named the
way: the cast `sample_field` already had, kept in place. Cost: two review
rounds and about 50 minutes, with every table measured again. Would have
removed it: reading fn-16's hunks in `light.rs` before choosing where the
cast lives; `git merge-tree` against the open branch shows them in seconds.

## 2026-12-13, gate: the driver refuses devices in bursts with the card free

Doing: the fourth and fifth full gates, with 1.8 of 10 GB of the card in
use and the other job gone. Hindered by: `Gpu::request` still answered
"Parent device is lost" to 2 of 65 and then 17 of 81 render tests, a
different set each run, the 17 inside one second. The kernel log has the
cause: `NVRM: ... GspRmAlloc failed ... NV_ERR_STATE_IN_USE` and
`NV_ERR_NO_MEMORY` from the driver (620.85.02), in bursts from 13:12 on,
some while no gate of this build ran. Cost: two gate runs, about 20
minutes, and a rebase in between that neither run could prove on the card.
Would have removed it: nothing in the repository; the desk's driver after
an afternoon at 9.6 GB, reported and not specced. A gate that named the
kernel's last `NVRM` line beside a device refusal would have saved the
search.
