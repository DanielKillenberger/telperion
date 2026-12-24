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

## 2026-12-23 13:55, two plugin check runs cut off unseen (R3)

I had lowered every Unreal run to 10 GB so it would start sooner. The Years check needs more, was
killed at the cap twice near its end, and my script printed only the passes up to there. Cost: two
runs of 6 minutes, and one wrong count in a commit message that was not pushed yet. The script asks for
13 GB now and says so when a run did not end.

What would remove it: nothing in the repository. My own script threw the exit code away.

## 2026-12-23 14:21, the Blossoms check held the card for 21 minutes

It compared the vertices of 66,650 flowers with every other one in reach: 11 minutes for its first of
five questions, on one thread, while four builders waited for the card. The host stopped it. The
script also passed the lock on to services that outlive the editor.

What would remove it: done in this change. The audit asks whether each stalk reaches the wood, the
script ends a run after 10 minutes, and the lock stays with it.

## 2026-12-23 14:38, a test that hangs on the new driver held the card for 11 minutes

I reran five failed picture tests on the card without a time limit, and `concurrent_request` never ends
on driver 620.85.02. Every card job of mine has a limit of 10 minutes now.

## 2026-12-23 15:20, my checks held 8 to 12 GB while they waited for the card

`ue-visual-qa.sh` compiles first and asks for the card afterwards, inside the memory it was given. Twice it
stood there for 6 minutes while five other jobs waited for that memory. My runs now ask for both together
(`telperion-heavy N --card`), which puts about two minutes of compiling into the turn on the card.

What would remove it: compile in one job and check in the next, so neither waits with the other's share.

## 2026-12-23 15:25, master's leaf material did not compile in Unreal

#332 gave a shader function one more argument and left the cooked material as it was. Nothing without
Unreal could notice, so the first run after taking master in showed plain leaves. It cost me one stopped
run and a recook, about 20 minutes.

What would remove it: done in this change. `cooked_materials.rs` holds the cooked materials' calls to the
shaders' signatures, in CI and in a second.

## 2026-12-23 16:15, a crash that was another checkout's object file

Every checkout builds its Unreal checks in one folder under /tmp, one after the other. The sources were
copied with their old times, so `TelperionMeshDraft.cpp`, compiled there for another checkout minutes
before, counted as up to date in mine. Three checks crashed inside a structure of two different sizes. It
cost about 40 minutes to find.

What would remove it: done in this change. The copies carry the time of the copy, so all of them compile;
27 of 28 already did.

## 2026-12-23 21:10, waiting for a machine without other jobs

One comparison of the film's forest needs three runs of two minutes, in turns. Between 20:31 and 21:30
other builds' gates ran without a break, two or three at once, so each run waited 10 to 30 minutes for
quiet and then went ahead without it. It cost about an hour for two runs.

What would remove it: a turn on the whole machine in the heavy queue, for a few minutes, as there is one
for the card.

## 2026-12-23 21:30, a timing of the library I had just replaced

My script put the plugin into the copy of the film but took the Rust library as it last lay in
`target/release`. The first run after the change to the core therefore measured the old wood. The
triangle counts beside the timing showed it. It cost 20 minutes.

What would remove it: done, the script builds the library first.

## 2026-12-23 23:00, a timing of a plugin that had not compiled

A build failed on a missing include and my script went on with the old binary, so one full take measured the
plugin from before the change. It cost 10 minutes.

What would remove it: done, the script stops unless the build says "Succeeded".

## 2026-12-24 00:06, the Years check ran out of memory

The check builds dozens of trees without drawing in between, and Unreal keeps what they held on the card until it
draws again. The larger wood levels took it past 12 GB, and the run was killed after its last checks had passed.
It cost 70 minutes.

What would remove it: done in this change, `Clear` ends the renderer's frames, and that gives the memory back. A
first fix without ending them passed once and then failed twice. The check now stays at 7 GB, file cache included.

## 2026-12-24 02:40, one card for six builds

Seven sessions shared the card. Each Unreal run waited 5 to 20 minutes for its turn and then took 1 to 3, and the
load of the others (4 to 17) moved the timings by a tenth, so every comparison needs two pairs in turns. It cost
about 90 minutes in one night.

What would remove it: a count of the card's own milliseconds beside the frame time in `--distances`, which the
processor's load does not move. Then one pair is enough.

## 2026-12-24 05:40, a run killed by a cap I had set too low

To get a turn sooner I asked for 10 GB for the film's timings in place of 12. The run was killed at its start and went
to the end of the queue. It cost 15 minutes.

What would remove it: done, `hold.sh` asks for 12 GB and puts several short runs under one turn, still below the
queue's 10 minutes. Queued one by one, each run of 1 to 3 minutes had waited 10 to 30.

## 2026-12-24 08:55, the card half of the gate takes two hours beside others

Its 13 parts ran 20 minutes together, but each queued behind three to six other jobs, so the command took 1 h 50 min.
Then the limit on my background commands ended it before its last part, and I ran that one by hand.

What would remove it: when the queue is this full, let a gate hold the card for several short parts in one turn, up to
the queue's 10 minutes.
