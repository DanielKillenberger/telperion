# Friction

- 27 Dec 2026, timing: the desk's load was about 28 all session, so wall and processor seconds swung by 15 %, more than most candidates gain. Counting instructions inside the process repeats to 0.1 % and settled it. A small kept example that prints instructions beside milliseconds would have removed the detour.
- 27 Dec 2026, profiling: no sampling profiler was usable by an ordinary user on this machine, so a small one had to be written. That is the machine's setup, not the repository's.
- 27 Dec 2026, renderer module: each variant takes about two and a half minutes to build, because one crate holds the whole renderer.

## 27 Dec 2026, 03:45: a drawing half started on a card that was taken

The drawing half was started twice after the instruction to leave the card to Unreal had arrived, because the inbox was not read right before the start. The first run ended with the session's turn, before any test. The second used the card for about two and a half minutes and failed ten tests of part 3 with "Out of Memory". Cost: 8 minutes, and card memory taken from the Unreal run. What would have removed it: reading the inbox directly before the start, and a gate that names who holds the card's memory before it begins.

## 27 Dec 2026, 06:15: a drawing half passes every test and stays red on its budget

The drawing half of #428 ran beside a page on nine cores, an Unreal still and another checkout's drawing half. All 14 parts passed, but they took 1,759 processor seconds against 1,020; other checkouts' whole sets that night took 834 to 1,622. Part 7 also failed once, because `a_stage_outside_the_executor_interface_does_not_compile` builds every dependency from nothing the first time in a checkout, which took more than its 120 s. Counting instructions to tell the change from the load failed too: the driver's work is in the count, and the same code gave 739 and 392 billion. Cost: 30 minutes and a second run still owed. What would have removed it: that test's dependencies built with the gate's own build step, and a budget that is judged only when the machine is quiet, or against a base measured beside it.

## 27 Dec 2026, 08:20: a narrow test run used the card while it was kept for others

- **Doing:** the renderer's shader checks after a one-line change, `cargo test … -- shader_tests compile_size reach`.
- **What went wrong:** `reach` also matched two felling tests that draw, and some of `shader_tests` compute on the card. Up to 9 s on it, against the parent chat's word. The writer's mistake: the filter was not listed first.
- **What would have removed it:** a way to run the renderer's tests with no card at all, for instance an environment variable that makes the tests' `gpu()` answer none, so that "no card" is a switch and not a guess from test names.
