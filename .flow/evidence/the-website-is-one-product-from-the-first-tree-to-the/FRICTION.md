27 Dec 2026 — The system Chromium returned no WebGPU adapter under the Vulkan flags. Two launches and a timeout cost about one minute. A short adapter probe before starting a capture would avoid the timeout. Local browser setup only.

27 Dec 2026 — A narrow router and HUD Vitest run triggered the global node_buffer release build, over a minute before the tests started. Only builds that consume that native binary need the setup.

27 Dec 2026 — Reusing an ignored Wasm file from another checkout for the first layout pass left the CPU portraits unable to read this catalogue. A clean local binding build and another check cost about two minutes. Use the checkout’s own build for all catalogue checks.

27 Dec 2026 — The export harness exhausted a 1.9 GiB local browser scope while exercising its full set of GLBs, before it reached layout checks. It cost one scoped run. A separate UI check with the existing mock stage can exercise navigation without retaining the GLB suite’s data.

27 Dec 2026 — The first post-integration browser run waited for the shared graphics device. One command had held the lock for 15 minutes and a second was ahead of this check. One minute of waiting so far. Schedule the short page captures between drawing suites. Local scheduling only.
