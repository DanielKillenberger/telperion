# Friction: the explorer shows trees no known tree resembles, and soon

## 2026-12-27: a squashed parent branch makes a clean merge conflict

Doing: bringing master into this branch, which was cut from #448, itself built on #435.

Hindered by: #435 landed as one squashed commit, so git saw both sides as having added the same 30 files, and reported about 30 conflicts that were none.

Cost: about 10 minutes, one aborted merge, and one comparison over 30 commits that ran past two minutes.

Would have removed it: recording the squash as merged in every branch stacked on it at the moment it lands (`git merge -s ours <squash>`, once the two trees are shown identical).

## 2026-12-27: drawing the curves of a water-storing tree can take ten times its growing

Doing: growing points where `/traits/wood/storageParenchyma` is above 0, for the comparison of ways.

Hindered by: `surface/samples.rs` `sample_unshaped` samples a branch's whole parent again whenever the tree stores water, and that parent its own, back to the ground; `rings::widths` asks it once per branch. One tree of 237,612 nodes grew in 1.5 s and took 21 s more to be drawn. No stage clock covers it: `rings_ms` and `wood_ms` read zero on the drawn path.

Cost: about 15 minutes, two runs that hung on one point, and a session in the debugger to find it.

Would have removed it: keeping each path's samples while its branches are walked, which should leave every byte as it is (not tried), and a clock on the curve stage. The generator is outside this spec, so this is reported and not done.

## 2026-12-27: the shell guard refuses scratch written by redirection

Doing: writing small measuring scripts to a scratch folder under `/var/tmp`.

Hindered by: the command guard refuses any `>` whose target it takes for a home path, also when that path only appears inside the text being written.

Cost: three refused commands, about 3 minutes.

Would have removed it: nothing in the repository; a local setup matter. Files are written with the editor's own tool instead.

## 27 Dec 2026, about 14:00: times taken beside other people's work

Measuring how soon twelve trees stand, with the machine at a load of 20 to 35 and the card shared. The same build gave 2.9 to 15 s a sheet, and the first draw's programs took 0.6 s once and 7 to 13 s another time. Cost: three repeated runs, about 12 minutes, and the 4 s of R4 could not be judged. What would remove it: a few quiet minutes named ahead for the one run that decides.

## 27 Dec 2026, about 14:10: a colour that moved every leaf

Bark colours and leaf shapes were drawn from one sequence of numbers, so a new bark colour gave every tree other leaves, and pictures already judged no longer matched their numbers. Cost: 10 minutes and two runs of 120 trees. Removed: colours have a sequence of their own.

## 27 Dec 2026, through the day: three shells of a scratch page

A scratch page outside the repository needs the workspace's aliases by hand (`@telperion/render/*`, its bindings, the Studio's folders), found one failed run at a time. Cost: about 15 minutes. What would remove it: one exported alias list that `vite.workspace.ts` and scratch servers both read whole. And cargo's lock on the build directory made a vitest run wait until it timed out once: two minutes.

## 27 Dec 2026, about 14:40: the live checks need a built site and a library

`explore.mjs` and `first-visit.mjs` ask for a site with its local library behind it, not the development server. Building it, preparing the library and finding a free port were steps by hand. Cost: about 10 minutes. What would remove it: one command that builds, prepares, serves and runs the checks that are named.

## 27 Dec 2026, about 14:55: a slot on the card that gave nothing

Two runs met the time limit set for them, and `timeout` ended the readers of their output with them, so neither left a word. Cost: a slot of 5 minutes. An earlier run began beside its own check for free memory on the card, not after it, and drew with 1 GB free where 2 GB were asked. What removes both, done in the scratch scripts: a run that checks the card itself before it starts, and writes to a file. What would remove it for all: the browser checks in the repository doing the same.

## 27 Dec 2026, 15:22 to 15:24: the card's mapping window full with several jobs

The memory run over fifteen sheets lost its device while others drew on the same card. Cost: about 15 minutes to find that the card's memory was not the cause. What would remove it: the browser checks reading the window's free part (`nvidia-smi -q -d MEMORY`, BAR1) beside the free memory before they start.
