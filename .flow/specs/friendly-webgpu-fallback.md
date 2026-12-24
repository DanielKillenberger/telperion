---
id: friendly-webgpu-fallback
title: Help visitors start Telperion when WebGPU is unavailable
after: [extract-renderer-and-consumer-apps]
---

## Goal

Give visitors in Studio, Landscape and Grove a way to open the same tree or scene in a capable browser.

## Acceptance Criteria

- **R1** Distinguish a missing API, no hardware adapter, software only and a refused GPU device. Show the specific limit and keep unrelated errors on their existing paths.
- **R2** Explain live GPU compute, opening from chat, browser versions, acceleration and Linux Chrome checks. Copy the full URL with confirmation, reload, credit Daniel and disclose the exact diagnostic on demand.
- **R3** Check both [desktop](../../evidence/friendly-webgpu-fallback/desktop.png) and [phone](../../evidence/friendly-webgpu-fallback/phone.png) for legibility and overflow.

## Boundaries

Only the private render package, app TypeScript and CSS, tests and Flow records change. No change to renderer selection, generation, HTML, public assets or site configuration.

## Decision Context

On efa323d19, a null requestAdapter result exposed “WebGPU is unavailable: No suitable graphics adapter found” and backend lists on all three pages. With navigator.gpu missing, Studio still showed that list while Landscape and Grove gave Chromium-only advice. Check capability before mounting a canvas and preserve actual renderer errors when present.

## Browser proof

With WebGPU missing and with requestAdapter returning null, headless Chromium showed the card on all three pages at 1280×900, 390×844 and 375×812. No overflow at rest or horizontal overflow with details open. Verified exact diagnostics, full URL copying, blocked clipboard recovery, reload and the existing browser tests’ alert and Landscape error selectors.

## Friction

On 13 Dec 2026 a redundant server launch queued for about a minute after resuming. Check for the surviving server first. This was local setup.

The session browser did not respond within five minutes. Headless Playwright allowed both pre-load stubs and hardware Vulkan checks. The GPU queue took about five minutes. For Grove, read the draw count instead of parsing compact foliage labels, which cost 45 seconds on the first check. MergeFoundry review requests also waited over ten minutes without acknowledgement. Reuse request IDs when retrying. These were local tooling delays.

## Checks on 068f2a43b

Studio rendered 66,198 foliage instances and Grove drew during growth. Landscape streaming QA reached 256 mature trees with zero browser errors and nine uploads during movement. Typecheck, site build, 274 Vitest tests and the local gate passed. The gate ran 393 Jev tests and reused matching green receipts for the unchanged core, renderer and Wasm suites.

## Review corrections

Studio now retains invalid recipe and look alerts on the card. On 068f2a43b, a missing API with `?%2Funknown=1&look=Invalid` hid both. Both appeared and dismissed independently after the fix. Only acquisition and limits failures get device guidance. The wood-program validation diagnostic failed this distinction before the fix and passed afterward.

The renderer reads `GPUAdapter.info` through the pinned wgpu backend. [Chrome added that property in 127](https://developer.chrome.com/blog/new-in-webgpu-127), so the card identifies 113 as the WebGPU launch and recommends current desktop Chrome or Edge. Rechecked both missing-API and no-adapter paths on all three apps and viewport sizes.
