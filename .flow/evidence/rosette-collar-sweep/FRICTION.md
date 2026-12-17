17 Dec 2026. The temporary ring probe used the grower's trait path on the public family, costing one compile and roughly 30 seconds of queue time. Use `traits.form.shoot_max_m` on the family. The reproducing test queued behind other 8 GB jobs, so the remaining measurements and renders share one queued build.

17 Dec 2026. The red test waited one minute and the candidate build waited over two minutes for memory admission while a benchmark, a Wasm build and a GPU-lock waiter occupied three scopes. Acquire the shared GPU lock only for the render phase, after compilation. Keep raw measurements and verdicts independent of queue time.

17 Dec 2026. The admitted compile was terminated by signal 15 about 44 seconds into its scope, before any test result. The wrapper logged no memory-limit message. The completed Wasm and Forest baseline was retained for comparison, so only the uncompleted steps re-entered the queue.
