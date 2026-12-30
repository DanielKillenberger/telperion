---
id: a-bake-in-unreal-costs-no-frame-over-100-ms
title: A bake in Unreal costs no frame over 100 ms
after: [play-starts-at-once-in-unreal-and-trees-appear-as-they-are]
---

## Goal

While the Unreal plugin makes a level's trees in the background, no frame takes longer than 100 ms because of it. `play-starts-at-once-in-unreal-and-trees-appear-as-they-are` missed that bar by a little: one frame of 140 ms in three quiet starts, several per start on a busy machine, most of them while a species' bark is baked.

Who asked: the host, 29 Dec 2026.

## What is known

Measured on 29 Dec 2026, 22:35 to 23:09, one Linux PC with an RTX 3080 and 32 threads, Unreal 5.9, the packaged game with a warm driver cache, nine trees of seven species. The only change between the starts is the number of threads that bake. Counted are frames over 100 ms after the level's own first two. The load is the machine's when the start ended; other work ran beside it.

| Threads that bake | Frames over 100 ms, rounds 1, 2, 3 | Longest | Last tree | Load |
|---|---|---|---|---|
| 30, as shipped | 4, 4, 8 | 407 ms | 11.7, 12.6, 15.4 s | 26, 28, 22 |
| 24 | 0, 9, 0 | 213 ms | 10.5, 18.3, 9.6 s | 20, 29, 8 |
| 20 | 2, 3, 0 | 224 ms | 11.2, 12.3, 13.5 s | 19, 19, 16 |
| 0.7.0, game halted | none after the halt | | 11.2, 10.2, 9.3 s | 32, 19, 10 |

The first tree stood after 3.1 to 4.6 s in all nine starts.

- **Fewer threads are no cure.** With 20 of 32 there are cores to spare, and frames of up to 224 ms still fall in two starts of three. In round 3 the last tree then stands 46 % later than with 0.7.0, past the third that spec allows. There may be fewer such frames with fewer threads; three starts under changing load do not settle it.
- **The machine's other work seems to matter more than the number.** The quietest start of the table had none, with 24 threads, and neither had one with 30 threads right after it.
- **Not the cause, by the 25 long bake frames of the nine starts:** an upload (none fell in one), pages fetched from disk or swap (none), the graphics card's own work (26 ms at most), a shader the driver compiles (a halt in two of them, 49 ms at most). Waiting for a core explains little: the game thread stood ready without one for 2 to 34 ms, the render thread for 4 to 49 ms.
- **What the threads wait on, a lead and not a proof.** Two starts were sampled every few ms, with 30 and 8 threads. Neither had a bake frame over 100 ms; the longest in a bake was 87 ms, with 30 threads. In it Unreal's submission thread slept for 77 % of the frame on a lock that passes on priority (`rt_mutex_schedule`), and the game, render and RHI threads waited behind it. Outside the tree work no sample shows that lock. Of the game's program and the graphics driver's libraries looked at, only the driver's `libnvidia-glsi` asks for such locks, so it is probably one inside the driver.
- **Not known:** which thread holds that lock, why a bake makes it hold longer, and whether another driver or Windows shows the same. The bake itself calls nothing of the driver.

## Acceptance Criteria

- **R1:** The thread that holds the lock during a long bake frame is named, from a run that catches a frame over 100 ms.
- **R2:** In ten starts each of the level with trees, before and after in turn, no frame after the level's own first two is over 100 ms because of a tree. The load of each start is written beside it.
- **R3:** The last tree stands at most a third later than with 0.7.0, and the first tree no later than before.
- **R4:** The trees are the same, by the `Start` checks.

## Boundaries

- No coarser bake and no stand-in tree.
- Not the uploads: none fell in a long frame.

## Decision Context

- Next thing to try (builder, 29 Dec 2026): start the game as a child of a debugger or trace it as root, stop it when the submission thread has slept on the lock for over 50 ms, and read every thread's stack. This machine lets no other process read them.
- Then try one bake in pieces with short rests, which tells whether the bake's memory traffic or its thread count is what matters. Both are guesses.
- Parked by the builder: the host decides whether it is worth more time for one frame in three quiet starts.
