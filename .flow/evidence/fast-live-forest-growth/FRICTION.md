# Friction · fast-live-forest-growth

## 13 Dec 2026, 23:50 · the card refuses every new device

Running the first GPU tests of this build (`flock /tmp/telperion-gpu.lock cargo test --profile ci -p telperion-render --lib -- forest::streaming`). All eight fail in 0.2 s at `Gpu::request` with `the GPU device was refused on the device request: Parent device is lost`, inside and outside the agent sandbox, three retries five seconds apart. `vulkaninfo` still lists the RTX 3080 and `nvidia-smi` shows 1.9 of 10 GiB used. The kernel log explains it: `NVRM: GPU0 rpcRmApiAlloc_GSP: GspRmAlloc failed ... NV_ERR_STATE_IN_USE` from `kernel_channel.c`, first at 13:12 today, 1,438 times in the three hours before this entry and 127 times in the two minutes of retries. The driver cannot allocate a channel, so no process can open a new Vulkan device; ones already open keep working. Five headless `playwright-mcp` Chrome instances and four desktop GPU processes hold the card.

Cost: about 10 minutes to tell a host fault from a defect in the change. Every GPU test of this spec and the browser benchmark wait on it.

What would remove it: a local setup problem on the owner's machine, reported and not specced. Closing whatever leaked the channels, or a driver reload or reboot, should clear it. A one-line preflight (`vulkaninfo` cannot see this; a device request can) before a goal run dispatches GPU work would have caught it before any child started.

## 14 Dec 2026, 00:10 · still refused; no software adapter stands in

Retried one GPU test under the lock about 20 minutes after the entry above: the same refusal, with 208 more `NVRM` lines in those 20 minutes. Tried the Vulkan loader on Chromium's bundled SwiftShader (`VK_ICD_FILENAMES=.../vk_swiftshader_icd.json`) to at least run the pixel comparisons on a CPU: no use, and rightly so, since `Gpu::request` refuses a CPU adapter by name (`FallbackOnly`) and the browser harness goes through the same request.

Cost: 10 more minutes, and the whole GPU half of this spec's proof: eight renderer tests of the changed paths, `tests/forest.rs`, and the browser benchmark that the acceptance numbers are read from.

What it changed in the build: the arenas' placement was given a test that needs no device (`forest::tree::packed::tests`, bytes and spans compared against a fresh forest), and the worker side was measured in node (`bench/`). Neither replaces the browser run. What would remove it is unchanged: the host's driver has to be reset before the goal's GPU work can be verified.

## 14 Dec 2026, about 00:20 · the split that bought nothing (written 00:45)

With every tree in the foreground the 12-worker run stood at 21 s, so the step and the pack of a year were sent as two jobs, meaning the next year's steps could go out while the packs were still being drawn. The critical path did not move: a worker's next steps queue behind its own packs, and the run took as long. Reverted whole.

Cost: one rewrite of the worker protocol and its tests, thrown away. What would have removed it: reading the node benchmark's per-worker busy time before changing the protocol; the workers were already never idle.

## 14 Dec 2026, 00:30 · the browser harness reports no adapter

`flock /tmp/telperion-gpu.lock npm run test:landscape` ends at once with exit 2, `INCONCLUSIVE: headless Chromium WebGPU unavailable (no hardware GPU adapter; the only one offered was the software fallback)`.

What it changed: a browser benchmark that needs no WebGPU (`bench/browser/`) was written to at least put the real pool, scheduler and Web Workers under a real frame loop, in MergeFoundry's session browser. It leaves out the GPU; the acceptance run waits on the host.
