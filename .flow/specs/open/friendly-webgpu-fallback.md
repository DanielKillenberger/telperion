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
