17 Dec 2026 — The baseline build has waited over 30 s for RAM admission while three other queued jobs hold reservations. Working on source in parallel. Staggering baseline collection or reusing signed baseline measurements for one revision would shorten this wait.

17 Dec 2026 — The two visual diagnostics waited over five minutes outside the queue while three other gap builds held memory reservations. Batched the next run with native checks and Wasm builds to reduce repeated admission waits. A reservation schedule per builder would make isolated GPU checks easier.

17 Dec 2026 — The final capture job queued at 16:51:17 and waited over six minutes before it could take an 8 GB scope. At 16:52 two admitted jobs were themselves waiting for /tmp/telperion-gpu.lock. Acquiring the shared GPU lock before admission for GPU-only jobs would free those reservations for CPU builds. This is local orchestration, outside the generator change.

17 Dec 2026 — The full gate has waited 13 minutes for its 8 GB reservation since 17:00:33. The queue polls for free memory every 30 seconds. Several later jobs have entered while this one waits. FIFO admission across the parallel local builds would make wait times predictable.

17 Dec 2026 — The second full gate was terminated with signal 15 while waiting from 17:37:58 to 17:44:28, before any build or test. The cause is unknown. Requeued with visible progress at 17:44:45. A durable FIFO queue with admission and cancellation reporting would prevent an unnoticed loss of place.

17 Dec 2026 — After 498 s of tests, seven RTX assertions needed an independent base comparison (about two minutes). The gate also lost its process with signal 15 at 18:06:04 during the no-geometry tail. The completed nextest summary survived. Running the tail directly costs another build admission. A known-failure comparison at the same revision and a durable local gate process would separate base failures from queue interruptions.

17 Dec 2026 — During rebase the merged branch had taken both wire 406 and rosette validation rank 30. The second parameter reference build queued over one minute alongside the other focused checks. Checking both ranks together before starting generation avoids the second queue admission.

17 Dec 2026 — After four minutes waiting on CI for the rebase, the combined package exceeded the absolute main Wasm ceiling by 17,378 bytes. Both PRs fit separately. Measuring the package against the combined source before pushing would reveal the collision earlier. The host chose linker compression within the existing ceiling.
