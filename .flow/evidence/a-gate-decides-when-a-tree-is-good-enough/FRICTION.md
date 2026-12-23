# Friction

- 23 Dec 2026, 09:15. Drawing the benchmark items. Two other jobs on this machine had each taken one of two shared things and waited for the other: the gate held the graphics lock and waited for 8 GB of room, an Unreal render held 12 GB of room and waited for the lock. My own drawing run claimed 3 GB and queued behind both. Cost: 10 minutes with nothing drawn. It came loose when I stopped my run. Remedy: one order for everybody, graphics lock first and `telperion-heavy` inside it, as `draw.py` does now; better, a `telperion-heavy --gpu` flag that takes both in that order.
- 23 Dec 2026, 09:20. The command guard refused `git -C $VAR`, a redirect into the home folder and `rm -r` on a full path. Cost: 5 minutes. Remedy: none needed in the repository; literal paths and the Write tool work.
- 23 Dec 2026, 09:28. Building reference packs. About 25 helpers asked Wikimedia Commons for photographs at once and nearly all got HTTP 429 (too many requests); each then retried on its own. Cost: about 20 minutes in which facts were found but almost no photographs. Remedy, done: `refs.py` now spaces all requests of the machine through one lock file and obeys `Retry-After`. For the screening of 183 species, photographs are the slowest step and must be fetched by one queue.
- 23 Dec 2026, 09:28. Five instructions from the parent chat had waited about 20 minutes unread, because a child session is not told that its inbox has something new. Remedy: read the inbox at every step; better, MergeFoundry shows a waiting instruction in the child's next tool result.
- 23 Dec 2026, 10:27. Waiting for the graphics card. The lock file is one lock for everything, and other sessions hold it for whole test runs: 09:49 to 09:59, 10:01 to 10:09 and since 10:19 I waited while a render test suite kept it, most of that time without using the card (13 % load). Cost so far: about 25 minutes for 20 items that take 6 minutes to draw. Remedy: the lock belongs around each test that opens the card, not around the suite; and a screening run should draw all its items first, overnight, in few long holds.
- 23 Dec 2026, 10:43. The first entry's remedy was the wrong way round. With the graphics lock outside and `telperion-heavy` inside, my job held the card while it waited for memory, and everybody waited for me. The right order is memory outside, card inside, a few minutes at a time; `draw.py` does that since 10:43. Cost: the card stood idle from 10:19 to 10:43. Remedy: write this one order into `docs/gpu-tests.md`, or give `telperion-heavy` a `--gpu` flag that takes both.

## 23 Dec 2026, the visitor bench gave its visitors unreadable pictures

Doing: running the 18 visitor sessions of part 2 C. What hindered: the bench handed out the name of a picture where the relay hands out its bytes, so the client wrote 57-byte stubs. I had tried the bench by looking at the server's own file, not at the one a visitor opens. Cost: 12 visitor sessions, about 1 M subagent tokens and 15 minutes. What would have removed it: one trial visit to its end, reading the visitor's last message, before starting the rest.

## 23 Dec 2026, waiting for the graphics card

Doing: drawing the last 28 confirmation trees, 13 minutes of work. What hindered: the card's lock was held first by a film recording, then by the release, for about 35 minutes, part of it with the card at 4 % load. What would have removed it: holders that take the lock per job. The other sessions were told by the parent.

## 23 Dec 2026, a helper script overwrote the list of known trees

Doing: checking the known trees of batch 2. What hindered: `raw/tools/controls.py` writes the list every run, and the list had been trimmed by hand, so the next batch could not find one of its known trees. Cost: 3 minutes. Removed: the trimming is in the script now.

## 23 Dec 2026, cards drawn that nobody could use

Doing: drawing the library cards for the screening. What hindered: Node 26 no longer knows `--experimental-transform-types`, and the card painter on master draws thin leaves and leaves out aerial roots. Cost: about 15 minutes, and the first batch had to be judged again without cards for seven species. What would have removed it: a look at three cards by eye before a batch goes to the judges, and the Node version pinned in the repository.

## 23 Dec 2026, sizes given as a lower bound

Doing: judging batch 1. What hindered: the Royal Horticultural Society writes "wider than 8 metres" for every large tree and the numbers rule read 8 m as the upper end. Cost: 10 minutes and a second look at one species. Removed: `least` in `refs.py`.

## 23 Dec 2026, instructions unread again

Doing: screening batches 2 to 6 and searching photographs. What hindered: three instructions of the parent chat waited 23, 90 and 85 minutes, among them the new first priority and a wrong measure; `execution_inbox` returns 70 KB, so I had stopped calling it. Cost: about 25 minutes of work in the wrong order. What would have removed it: a short note in the child's next tool result that an instruction waits. Until then: `execution_get` on the session's own delegation at every step, which is small.

## 23 Dec 2026, the photograph search refused us

Doing: finding photographs for the owner's pairs. What hindered: the Wikimedia Commons search answered "too busy" as if it were a normal, empty answer, so for a while it looked as though there were no photographs. Cost: about 25 minutes. Removed: `refs.py` tries again on such an answer and asks no faster than every 5 seconds, and the pictures came from Commons categories and iNaturalist instead of the search.

## 23 Dec 2026, the graphics card held for more than 12 minutes by one job

Doing: drawing the owner's leaf close-ups. What hindered: an Unreal check kept the card's lock beyond the agreed 10 minutes, with about six jobs waiting. Cost: about 15 minutes. What removed it: the same code version built on the MacBook in 25 seconds, where a whole round of tries takes 4 minutes. Remedy: draw stills there first; keep the desk's card for what needs it.

## 23 Dec 2026: no reference photograph carries a stage
Matching ten species by age was slow (total not timed). Commons pages rarely give age or size, each species' category takes 2 to 3 minutes to fetch, and Atlas cedar is filed under another name. The desk had no memory free, so growing and drawing at other ages moved to the MacBook. What would have removed it: a stage field in the reference packs, filled in when a photograph is chosen.

## 23 Dec 2026, one trunk picture that never came

- Doing: four stills of one trunk, to settle the taper question.
- Slowed by: the queue for the card, twice, about six minutes and then more than two; the second job was ended to relieve the desk.
- Cost: at least eight minutes of waiting, no picture. The numbers took about four minutes and answered most of it.
- Would have removed it: queuing the picture first, in the background, while the numbers ran.
