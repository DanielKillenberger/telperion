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
