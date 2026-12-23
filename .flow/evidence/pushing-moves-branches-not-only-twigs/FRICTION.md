# Friction

## 22 Dec 2026, 20:10-20:20: the first measurement counted swept pieces

`push_reach` measured one swept run at a time and called it a branch. A visible branch is 2 to 11 runs, so the thin rows read low and the numbers sent to the parent had to be corrected. Cost: about 25 minutes. Would have removed it: a line in the curve's documentation that a run is a swept piece, not a branch.

## 22 Dec 2026, 21:15-22:40: the machine's queue

Every measurement and picture went through `telperion-heavy`; waits of 30 s to 5 minutes for a job of 3 to 20 s, and two foreground commands hit the 10-minute limit of the shell while still queued. Cost: about 50 minutes over the evening. The parent's smaller reservations (3 GB for a picture or narrow test) cut most of it.

## 22 Dec 2026: the command guard refuses safe commands

The guard stopped a heredoc with backticks in it, `rm -rf` of a scratch build folder of this worktree, and a read-only loop of `git -C "$c" status`. Each was rewritten as separate plain commands; the scratch folder `target/dbg` was left. Cost: about 5 minutes. A local setup matter.

## 22 Dec 2026, 21:55-22:40: joining the pieces stiffened the twigs, and no core test saw it

Reading a branch as one limb gave it a rigid core as wide as its bow, and more than half of all leaves fell inside it. The core tests were green; a render test that counts flexing points failed much later. Cost: about 45 minutes. Would have removed it: a core test that says how much of a tree's twigs can flex.

## 22 Dec 2026, 21:10-23:28: the parent's instructions were read two hours late

Three messages waited in the inbox while a joining rule was tuned that the first of them made unnecessary: the pine branch already drew a limb whole. Cost: about 100 minutes. Would have removed it: reading the inbox after each measurement, not only before the next push.

## 23 Dec 2026, 00:00-00:11: the landscape benchmark needs 5 GB

`telperion-heavy 3` killed it twice on its own cap, then it waited for 5 GB. Cost: about 8 minutes. Would have removed it: its measured size in `docs/gpu-tests.md`.

## 23 Dec 2026, 01:00-02:30: the live proof counted callbacks, not pictures

Every live run reported a frame each 16.7 ms while the pine really drew 28 pictures a second, because the renderer skips a callback when the card is busy. The fall was found only because one median looked wrong, after the review had said SHIP. Cost: about 90 minutes, a second fix and a fourth review round. Would have removed it: a count of drawn pictures from the renderer, or a line in `docs/gpu-tests.md` that a frame callback is not a picture.
