# Result

Measured on the owner's desktop (RTX 3080, 10 GB), 24 December 2026, beside other people's jobs.

## Video memory

`nvidia-smi`, read several times a second and summed over each job's scope.

| Job | Highest |
|---|--:|
| A part of the drawing gate, 39 runs of the 13 parts | 0.7 to 2.4 GB |
| Stills with `headless` (oak at 760x760 and 1920x1080, spruce at 1200x1200), the oak's Three.js page in WebGL and WebGPU, and the valley page with 256 trees, one after another in one job | 1.2 GB |
| The question whether a card answers | under 0.1 GB |
| The desktop | 1.8 GB |

So a part asks for 3 GB, the default is 2, and two parts fit beside each other.

## Memory

A part's highest peak was 3.0 GB in these runs, part 12, and 3.1 GB in the queue's log. It asks for 4 GB instead of 7.

## Two drawing halves at once

Three whole runs of `gate.py --device --full` with the new queue on a state folder of its own, inside a job of the installed one. "Cold" is a checkout whose driver had compiled no shader yet.

| Run | Test run, 13 parts | Processor seconds | Start to end |
|---|--:|--:|--:|
| Alone, cold | 404 s | 662 for the ten parts that passed, about 770 for all | 588 s, about 150 of them waiting for memory and listing the tests |
| Beside the next, warm | 354 s | 536 | 403 s |
| Beside the one above, cold | 403 s | 737 | 523 s, 81 of them listing the tests |

Both halves together took 523 s. A part's processor time does not follow its neighbour: part 2 used 317 s alone and 318 s beside the other run, part 4 29 and 30, part 7 38 and 40, all cold. So the budget of the parts counts processor seconds: 1.25 times 770, rounded up to the minute, is 1,020. A test that waits without working is still cut off at 120 s.

**Not green on master.** In all three runs, alone and together, the same three tests failed: `element_steps every_step_keeps_the_cover_and_colour_of_the_finest`, `prefix_lod crown_coverage_is_preserved_across_prefixes` and `thinning a_crown_of_small_leaves_draws_fewer_and_covers_the_same`. The other ten parts passed in each run. No test failed only when the card was shared.

No default drawing test holds a limit in milliseconds; those are ignored tests, run by hand. But two tests in `timing` check what a session counted only when nothing disturbed its frame times. After these runs they became a part of their own that has the card alone; the other parts share it.

## Jobs that outlive their session, and receipts for every checkout

Tried by hand on a queue with a state folder of its own: a detached job that ends with 3 is listed by `status` with its unit, `wait` gives 3 and its log holds its output; a detached `sleep 300` is ended by `cancel` with its number, and `wait` then gives 143.

What the gate's Rust suites read outside their key was looked up in two places: the compiler's own lists of inputs (`target/ci/deps/*.d`) for what is built in, and every `read_to_string`, `read_dir`, `File::open` and `Command` in the crates for what a test opens. Missing, and in the key now: `docs/generation-limits-inventory.json` and `crates/telperion-wasm/src` for `rust-core`, `apps/studio/scenarios.json` for `rust-render`, and the six generated Three.js shaders for `rust-wasm`, which the review found. Then the suites that draw nothing ran in a folder that held only what the keys name: 1,045 of 1,046 tests passed, and the one that failed reads `.flow/evidence/fn19/references.json` through a Python script. It is in `rust-core`'s key now, and that script passes in the folder with the file added. The render crate's tests were only looked up, not run that way. CI's receipts use the same key, so CI could skip those suites too when only these files changed.
