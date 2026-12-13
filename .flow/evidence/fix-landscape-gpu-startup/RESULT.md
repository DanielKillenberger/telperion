# Landscape "The GPU couldn't start this scene": diagnosis

Run on 13 Dec 2026, 15:08 to 15:20 CET, on the owner's desk (RTX 3080,
NVIDIA open kernel module 620.85.02, Linux 7.3.6), against `ae0ec1115`
served by `npm run dev`.

## Outcome

The card is the desk's NVIDIA driver refusing a new Vulkan device. No
page causes it and no page can prevent it. The driver currently has room
for two more live Vulkan devices on the whole machine; whichever process
asks for the next one is refused until one is let go. Landscape, Grove and
Studio are refused alike. No code was changed.

## Reproduction on `ae0ec1115`

Headless Chromium with the repository's hardware flags
(`tests/browser/landscape.mjs`), one page load at a time:

| Page | Loads | Card shown | Device requests | Overlapping | Refused |
|---|---:|---:|---:|---:|---:|
| `landscape.html`, reloaded | 8 | 8 | 8 | 0 | 8 |
| `landscape.html`, fresh context | 4 | 4 | 4 | 0 | 4 |
| `grove.html`, reloaded | 8 | 8 | 8 | 0 | 8 |
| `index.html` (Studio), reloaded | 8 | 8 | 16 | 8 | 16 |

Every load shows the reported headline, "The GPU couldn't start this
scene", and the same detail:

```
the GPU device was refused on the device request: JsValue(OperationError:
Failed to execute 'requestDevice' on 'GPUAdapter': vkCreateDevice failed
with VK_ERROR_INITIALIZATION_FAILED
    at CheckVkSuccessImpl (../../third_party/dawn/src/dawn/native/vulkan/VulkanError.cpp:106)
```

The kernel logs each refusal at the same second:
`NVRM: GPU0 kchangrpapiConstruct_IMPL: KernelChannelGroupApi alloc RPC to
vGpu Host failed`, `State in use [NV_ERR_STATE_IN_USE]`.

## The cause, measured without a browser

`device_slots.rs` asks wgpu's Vulkan backend for devices in one process:

| Probe | Result |
|---|---|
| `hold 1`, three runs | ok, ok, ok |
| `hold 4`: each asked for while the earlier ones live | ok ok REFUSED REFUSED |
| `hold 4` with 500 ms between requests | ok ok REFUSED REFUSED |
| `drop 4`: each let go before the next | ok ok ok ok |
| `threads 8`: eight at once | 8 of 8 REFUSED |
| process B `hold 2` while process A holds 2 | A: ok ok; B: REFUSED REFUSED |

The limit counts live devices on the whole machine, and time between
requests does not change it. `vk_probe.py` gives the same answer with
`vulkaninfo --summary`: 0 of 10 refused one at a time, 23 or 24 of 24
refused eight at a time, over four rounds.

Headless Chromium with Vulkan compositing holds Vulkan devices of its
own, so its WebGPU device is the third and is refused on every load. A
page asking for four devices in a row with no descriptor got four
refusals (`adapter.requestDevice()` alone, no limits, no features).

## When it began

The journal holds no such refusal from 25 Nov until 13 Dec 13:12:57,
which covers the first 12 hours of this boot and the whole previous boot
on the same driver. At 13:12:57 the driver ran out of memory while making
a channel group (`ctxBufPoolReserve: Failed to reserve memory`,
`NV_ERR_NO_MEMORY`); `NV_ERR_STATE_IN_USE` follows from 13:20:13, with
1,794 refused channel groups logged by 15:18. The card showed 2.1 GB of 10 GB in use while every
probe above ran, so memory is not what is short now.

Inferred, not measured: the out-of-memory event left the driver holding
channel groups it never gave back, and a restart returns them. The
earlier report of this state is
`.flow/evidence/short-forked-spruce-coarse-density/RESULT.md`.

## The brief's four mechanisms

1. **StrictMode double mount racing on one canvas.** Not on Landscape or
   Grove: each makes one device request per load, none overlapping. Their
   effects return after `loadModule()` when the first mount is already
   gone. Studio in development does make two overlapping requests per load
   (`createRenderer` has no such check). It is refused at the same rate.
2. **Worker pool and Wasm compile contending with the device request.**
   No. Grove and Studio start no workers and are refused identically, and
   so is `vulkaninfo`.
3. **Limits, `TIMESTAMP_QUERY`, or error handling.** No. A request with no
   descriptor is refused the same way. `webGpuIssue` classifies the message
   as `device` correctly and keeps the whole text; the `JsValue(...)`
   wrapper and the repeated line are wgpu's own rendering of the browser's
   error. Landscape's two awaits on the one creation promise both call
   `failFatal` with the same message, which changes nothing a visitor sees.
4. **Reproduce it.** Done, above.

## Why it looked random, and only on Landscape

Measured: a device request succeeds or fails by how many devices are live
at that instant, and other sessions' gates were starting and ending GPU
tests throughout. A five-second watch saw a lone `vulkaninfo` refused in 7
of 46 samples, each while another session's tests or this investigation's
own browser held devices. Inferred: a tab opened before 13:12, or one that reloads
into the slot it just freed, keeps working, while a tab opened later
needs a slot nobody has. Nothing measured separates Landscape from Studio.

## Live proof

Inconclusive, by `docs/gpu-tests.md`. The MergeFoundry session browser
has no WebGPU adapter (`requestAdapter` returns null, card "WebGPU
couldn't access your graphics processor"). Headless Chromium with a
hardware adapter is refused its device on every load while the desk is in
this state, so no page can be shown starting.

## Not run

`npm run typecheck`, `npm test`, `npm run site:build`, the two guards and
the gate: nothing they read changed. A `--full` gate would also fail in
`rust-render` on this desk for the reason above, and its tests would take
the two device slots other sessions and the owner's browser are sharing.
