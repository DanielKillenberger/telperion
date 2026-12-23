# Two devices closing at once hang NVIDIA's driver

Measured on 23 December 2026 on the owner's desktop: RTX 3080, NVIDIA driver 620.85.02, Linux 7.3.10. Every run had a timeout.

**The fault is the driver's.** Our renderer and wgpu only meet it. The renderer now stays clear of it.

## Before and after

| Program, its tests as threads of one process | Before | After |
|---|---|---|
| `concurrent_request` | froze in every run | passed 24 of 24, 6 to 10 s each |
| `canopy_terms` | froze in 4 of 5, killed at 80 s | passed 10 of 10, under 2 s each |
| render crate's lib tests, those named `shader` | 1 of 1 passed here; frozen for 10 minutes in another worktree | passed 2 of 2 |
| render crate's lib tests, all | not run | 406 passed, 53 s |

With the old renderer code and the new test, `concurrent_request` ended by itself after 60 s, twice, with "the graphics driver locked up: 8 devices opened and closed at once are not done after 60s".

## Why it is the driver

`threads.c` has neither Telperion nor wgpu in it. Eight threads each open a Vulkan device, close it and end, round after round.

| `threads.c` mode | Result, two runs each |
|---|---|
| `turns`: an instance per thread, made and closed in turns | froze in the first round, twice |
| `own`: an instance per thread, made in turns | the driver refused an instance, twice |
| `stay`: as `own`, and no thread ends before all have closed | the driver refused an instance, twice |
| `shared`: one instance for the process | kept going, twice |
| `shared-turns`: one instance, devices opened and closed in turns | kept going, twice |

The stacks of a frozen `concurrent_request` show the circle. One thread is inside `vkDestroyDevice` and waits for a driver thread to end. A thread that is ending sits in the driver's own exit handler (`libEGL_nvidia`, `libnvidia-eglcore`, `libnvidia-glsi`) and waits for a lock. The rest wait behind those two. With `WGPU_BACKEND=vulkan` the picture is the same, so OpenGL is not needed for it.

## What keeps the renderer clear of it

A probe opened devices through wgpu, eight at once for eight rounds, and left out one part at a time.

| Instance | OpenGL opened too | Devices closed | Result |
|---|---|---|---|
| one | no | in turns | 9 of 9 runs ended |
| one | no | at once | 2 of 3 froze |
| one per thread | no | in turns | 1 of 6 froze |
| one per thread | no | at once | 3 of 3 froze |
| one | yes | in turns | 6 of 6 failed in wgpu's OpenGL code (`BadAccess`) |

The renderer now does what the first row does (`crates/telperion-render/src/device.rs`).

**The order in which a renderer lets go matters on paper only so far.** wgpu's buffers and layouts hold the device as well, so `Renderer` and `ForestRenderer` let their `Gpu` go last; otherwise a buffer could close the device outside its turn. A trial that built eight renderers and closed them at once did not freeze with the old order either, in 3 runs of each kind. No test holds the order, since none could be made to fail without it.

## What this does not show

- **Browsers.** A page asks the browser for its device, and the browser talks to the driver. This code does not run there, and whether Chrome can meet the same fault was not tested.
- **Older drivers.** The same test failed on this desktop on 13 December 2026 with another driver error. Nobody recorded whether that was the same fault.
- **The Unreal plugin** opens no device of its own through this crate.

## Repeat it

```bash
cc -O1 -o /tmp/threads .flow/evidence/two-devices-closing-at-once-hang-the-driver/threads.c -lvulkan -lpthread
telperion-heavy 2 --card --minutes 2 -- timeout 60 /tmp/threads turns 30
```
