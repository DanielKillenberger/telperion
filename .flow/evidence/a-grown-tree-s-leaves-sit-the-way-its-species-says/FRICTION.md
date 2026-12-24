# Friction

## 24 Dec 2026, 01:05 to 01:17: the first build waited behind other sessions

A build of two example programs, about 3 minutes of work, waited 8 minutes in
`telperion-heavy`: three other checkouts held 8, 8 and 8 GB. Nothing was lost,
because the new code was written meanwhile. What would have removed it: a small
share of memory kept for jobs of 5 GB or less.

## 24 Dec 2026, 01:16: the harness starts rust-analyzer by itself

Editing a `.rs` file with the agent's edit tool starts a rust-analyzer of about
2 GB, outside the queue, on a desktop where none should stay open. Found by its
error report, ended by hand, and the edits went through scripts from then on.
What would have removed it: the language server switched off for this
repository's agents.

## 24 Dec 2026, from 02:50: a 6 GB drawing job waits while bigger ones hold the card

The three.js trial (about 8 minutes of work) and eight stills (about 20 seconds)
waited over 17 minutes each: another checkout's 8 GB drawing job held the card
for its whole 10 minutes, at 0 to 2 % use most of the time. The measurements also
read the checkout, so the leaf branch's new head had to be merged in a scratch
worktree meanwhile. What would have removed it: the card released while a job
only computes, or short drawing jobs let in between.
