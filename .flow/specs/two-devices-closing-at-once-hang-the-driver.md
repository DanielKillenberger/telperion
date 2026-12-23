---
id: two-devices-closing-at-once-hang-the-driver
title: Two devices closing at once no longer hang on NVIDIA's driver
---

## Goal

Since NVIDIA's driver 620.85.02, a process whose threads close their graphics devices at the same moment freezes for good. The owner's desktop lost the card for 10 to 15 minutes at a time to frozen test programs (23 Dec 2026). Our native renderer must close its devices without freezing, before 1.0.

## Acceptance Criteria

- **R1:** `devices_asked_for_at_once_all_arrive` ends and passes on the RTX 3080 in 10 of 10 runs, where it froze in every run before.
- **R2:** The programs seen frozen beside it, `canopy_terms` and the render crate's lib tests, end when `cargo test` runs their tests as threads of one process.
- **R3:** The record says whose fault it is, ours, wgpu's or the driver's, with the run that shows it.
- **R4:** `[inferred]` When the driver locks up again, the test says so within 60 s and ends its process.
- **R5:** `[inferred]` The test keeps its promise: every request gets a device, or the whole machine has none. A refusal of some requests, or in a later round, fails.

## Boundaries

- No retry, no ignore, and no lock that holds a device for its whole life: a process may still have several devices open.
- The browser path does not change: a page's devices belong to the browser.
- The four picture tests that fail on this card, and the gate's turns on the card, are pull requests of their own.

## Decision Context

- **The fault is the driver's.** A C program with neither Telperion nor wgpu in it freezes in the same place. [RESULT.md](../evidence/two-devices-closing-at-once-hang-the-driver/RESULT.md) has the runs and the stacks.
- **Three things together keep a process clear of it,** and leaving out any one of them failed in a run: one instance for the process, no OpenGL beside it, and devices closed one at a time.
- **OpenGL is now asked for by name.** A native process opens Vulkan, Metal or DirectX 12. `WGPU_BACKEND=gl` still selects OpenGL.
- **The lock sits in `Gpu`, not in the wgpu fork.** The fork would catch every close, but only this workspace builds against it (`docs/wgpu-fork.md`). `Gpu` lets its last hold go under the lock, so whatever owns a `Gpu` declares it last, as `Renderer` and `ForestRenderer` do.

## Open Questions

None.
