# Friction · forest-physical-felling

## 14 Dec 2026, about 01:50 · no browser on this host can draw the page

After the Rust suites were green, the live harness proof for the `web/` and shader changes. MergeFoundry's session browser opens `landscape.html` but `navigator.gpu.requestAdapter()` is null there; `tests/browser/landscape.mjs` under the GPU lock ends in 1.3 s with `INCONCLUSIVE` (headless Chromium offers only its software adapter, with or without `VK_LOADER_LAYERS_DISABLE`). The same wall `fast-live-forest-growth` reported.

Cost: about 15 minutes, most of it finding a check that needs no hardware adapter. It mattered: the change carried a WGSL error only Chrome's compiler reports (a screen derivative after a non-uniform return), which naga and 309 native GPU tests accepted. It was found by compiling the dumped modules in headless Chromium on the software adapter (`tint-compile.mjs`, 3 s for 22 modules).

What would remove it: the host needs a browser with a hardware adapter for the harness, which is the owner's machine and not the repository's. What the repository can do: run that compile in the gate. `every_shader_passes_tint` already exists but is ignored, because it needs a fetched Dawn binary; the Chromium route needs only the Playwright the repository already installs. Proposed as a line for a gate spec: a node check that dumps the shaders and compiles them in headless Chromium, reporting `inconclusive` only when Chromium offers no adapter at all.

## 14 Dec 2026, about 01:45 · the worktree had no `node_modules`

`npm run render:build` could not start. `npm ci` took 1 s from the cache. Cost: a minute. A worktree created for a child that owes `npm` checks could run it at creation.
