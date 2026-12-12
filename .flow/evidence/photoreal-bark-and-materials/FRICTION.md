12 Dec 2026, 17:13 Zurich. Base build queued for 4 ticks (120 s so far). The parallel twig probe and desktop leave under 8 GiB for admission. Stagger GPU runs and group related checks in one admitted scope. Local capacity issue.

12 Dec 2026, 17:29 Zurich. The original queue wait reached 23 ticks before admission. Two subsequent check batches each waited at least a tick. Combining separate shader trials and the initial Wasm build amortizes the wait.

12 Dec 2026, 17:48 Zurich. Queue waits of eight and four minutes between the isolation and variant batches overlapped the other branch's work. The live page returned HTTP 200 locally but the MergeFoundry browser call hung over two minutes. Run the existing headless Vulkan check against the same Vite URL inside the candidate batch.

12 Dec 2026, 17:50 Zurich. Rebuilding the local paired probe selected the core test artifact by mtime after the generation guard compiled it. One failed compile plus re-admission. Linked against the exact same core artifact as the successful base probe.

12 Dec 2026, 17:57 Zurich. The four-thread native batch passed, but the headless render run returned SKIP after the browser could not acquire a WebGPU adapter. A second Chromium probe adds one headless launch after the paired run. The repository bark probe itself hardcodes headed mode. Use a headless copy in the ignored evidence directory.

12 Dec 2026, 18:00 Zurich. Desktop memory dropped to 5–6 GiB available with no active heavy scope. The last probe waited four ticks and the next admitted run has waited over six. Informed the coordinator to stagger work. Keep using the full queue reservation.

12 Dec 2026, 18:09 Zurich. The queued final batch has waited 24 ticks. At 18:08 no heavy scope was running but the machine still had 4 GiB available and 55 GiB in swap. Admission needs 10 GiB available including the configured reserve. Defer the remaining work until the desk has room, without bypassing the queue.

12 Dec 2026, 20:55 Zurich. The checkpoint shell exited with SIGTERM during the fourth timing pair, after three complete pairs in about 75 seconds. Resume at the interrupted pair from the same binaries and discard its partial sample. Separate measurement logs per pair would make interrupted batches cheaper to resume.

12 Dec 2026, 20:57 Zurich. The resumed process stopped during pair five after about 40 seconds. A foreground queue invocation finished that pair in 23 seconds. Both incomplete pairs were excluded, retaining the first five complete pairs in chronological order.

12 Dec 2026, 21:41 Zurich. The gallery preview stopped after 20 seconds without a desktop screenshot. The concurrent verification shell returned SIGTERM even though its log contained all results through transmission. Rerun the requested narrow checks in a foreground scope and retry the gallery with fewer image elements. Keep long tool previews apart from the measurement shell.

12 Dec 2026, 21:54 Zurich. The timestamp validator rejected pair two of the optimized run because the base oak p95 was 2.4 times the median. This costs one complete pair, about 24 seconds. Keep the first five whole pairs with four valid Hero reports each and preserve all attempts in the local log. Schedule paired measurements on an idle GPU.
