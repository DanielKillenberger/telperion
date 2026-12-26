# Friction

## 2026-12-26: timed runs wait far longer than they run

Measuring the split needed a dozen runs with the card alone. A run takes 2 to 6 minutes; from about 14:15 each waited 10 to 40 minutes, because an exclusive job starts only when every shared one has ended, and new shared ones kept starting. What would have removed it: putting all variants into one long run before the first queue place, or an exclusive job that holds back shared jobs which arrive after it.

## 2026-12-26: the kept measuring patch had two hunks that were already merged

`native-timing-and-memory.patch` from the forest spec was refused in `standing.rs`, since those lines had landed on master. Cost: about 10 minutes. What would have removed it: making the kept patch against the merged head when a spec closes.

## 2026-12-26: small timed runs held the card mostly for growing

Of 32.6 minutes with the card alone, about 12 went to growing the wood, over 80 % in the runs with one or two variants. A grown tree's session cannot be written to a file today, so the wood grows anew in every run. What would have removed it: one long run with all variants, both views on one grown wood, asking for 5 GB instead of 12. The next timed runs do that.

## 2026-12-26: queued runs ended with my turn

Two runs that had waited over an hour were started from the shell and were gone when my turn ended. What would have removed it: `--detach`, which the queue's guide names for this.

## 2026-12-26: the timed run waited 77 minutes for a 7 minute run

It was ranked last for a time, then stood behind a 30 minute shared job. Two specs on master now name this. Built meanwhile: the comparison in step and the count.

## 2026-12-26: pictures in wind cannot be compared in one forest

Every picture moves the sway on, so a variant differs from itself as much as from another. One set of 147 pictures was useless. What would have removed it: a note in `docs/gpu-tests.md` that a comparison needs still air or two forests in step.

## 2026-12-26: the live check failed on its first tree under load

The landscape check wants the first tree within 5 s and got it after 12.8 s with the machine at load 13. Whether the change or the neighbours did it needs the base beside it, and that pair waited over an hour for the card alone and was then ended. What would have removed it: a start time that the check judges against the machine's load, or in a quiet window.
