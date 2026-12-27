# Friction

The first two entries are from the night of #417, the work before this one; they were held back so that its reviewed head did not move.

## 2026-12-27: a drawing half was killed by its own memory cap

The first run of `gate.py --device` on #417's last head was started under `telperion-heavy 1`, a cap of 1 GB, and was killed after 75 seconds while it compiled. Its log named no cause; the system journal did. Cost: about two minutes, and a new start. What would have removed it: the measured size of the drawing half beside its command in `AGENTS.md`, as the half without `--device` has it, or `telperion-heavy` saying in the log that the cap ended the job.

## 2026-12-27: other jobs' load failed checks that the change passes

At loads of 16 to 40 the drawing half used 1,885 of its 1,020 processor seconds with all 14 parts green, and the landscape check got its first tree after 6.2 s where 5 s are allowed. Master beside it took 11.4 s at load 40; at loads of 13 to 26 the same head took 1.1 to 2.4 s. A full card had ended earlier runs with "Out of Memory". Cost: about five hours from the first drawing half to the merge, most of it waiting for the card, and 17 minutes to run the pair that showed the cause. What would have removed it: a quiet turn for each check with a time in it, which the host then gave to six heads at once (962 of 1,020), and a landscape check that reports the machine's load with a missed first tree.

## 2026-12-27: a finished card turn was read 42 minutes late

The timed turn ended at 11:52. The command that should have reported it, `journalctl -f | grep -m1`, stays up until the journal writes another line for that unit, and none came; its two-hour limit ended it at 12:34. Cost: 42 minutes. What would have removed it: `telperion-heavy` with a start time, so that its own `wait` could be used.

## 27 Dec 2026, 12:47: a message from the parent stopped the scheduled builds

Preparing the second card turn. The builds were a background call of the session, waiting for 13:00; an instruction arriving at 12:43 ended that call with exit 144. Seen at once this time, since the call is its own watcher (`at.py`, the repair of the 42 lost minutes), so it cost about 3 minutes. Now the job runs under `telperion-heavy --detach`, which no message ends, and only the waiting is a background call. What would have removed it: a line in the build instructions that long jobs are always started detached.
