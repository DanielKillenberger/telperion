# Friction

## 2026-12-23 10:02, waiting for the graphics card (R1 probe)

Two orders of taking the shared machine lock each other out. One job ran
`flock <card> telperion-heavy 8 ...`: it held the card and waited for memory. My probe and another
session's Unreal ran `telperion-heavy 12 ... flock <card> ...`: each held 12 GB of reservation and
waited for the card. Nobody could move. Cost: 4.5 minutes, and it would not have ended by itself.

I withdrew my own run, which freed the other job. My runs now give the memory back when the card is
not free within 20 seconds.

What would remove it: one declared order for both locks, inside `telperion-heavy` itself (a `--gpu`
job takes the card's lock only when the memory is there too).

## 2026-12-23 11:08 and 11:19, probe runs killed at the memory cap (R1)

Three Unreal runs ended at their 12 GB cap. Two drew many variants in one launch, and the memory
grew with every variant that recreates the draw state. The third changed a read-only render setting,
and 29 shader compilers started at once. Cost: about 25 minutes of card time.

What would remove it: one frame per launch, which peaked at 9.2 GB, and four shader compilers. Both
are in the local scripts now.

## 2026-12-23 11:31, four card runs against a standing instruction

The host had asked at 11:14 for no new card runs before the release. I read the inbox at 11:42, after
four short runs. Cost: about 5 minutes of the release's card time. I now read the inbox before each run.

## 2026-12-23 12:35, 28 minutes waiting for memory (R3)

A one-minute bench asked for 12 GB and never got them: the load went from 15 to 116, and smaller jobs
that ask later are let in first. My own wait loop hid the queue's messages, so I noticed late. It asks for
10 GB now (it peaked at 8.7).

What would remove it: `telperion-heavy` letting jobs in by age, so that small ones cannot pass a large
one for ever.
