# Studio Fit loop

Reviewed code d87cc5c715053a637c31ffa3eb8d655cdac92e28, stacked on #194
at 856cdc11de54399d07dfdd00cb3591c1853ce4cf. Independent Codex review
returned SHIP with no open findings. No credentials or provider traffic
were needed for these checks.

## Checks on 13 December 2026

- Both pre-gate guards passed (2 passed, 1 ignored each). The full gate
  started at 7050137e6 while review was in progress. It reported failure
  only for rust-render. Of 1,353 nextest cases, 1,288 passed and 65 failed,
  with 53 skipped. Every failed case named GPU out-of-memory or insufficient
  memory. The RTX 3080 had about 9,500 MiB of 10,240 MiB in use before
  testing, with training running. Training continued untouched.
- Package build and size ceilings, rust-core, rust-wasm, rust-jev, rust-tune,
  core without geometry (137 passed), npm test (292 passed in 37 files)
  and typecheck passed. The Rust stage finished before the final Wasm
  sentinel fix. Final `cargo test -p telperion-tune -- --test-threads=1`
  passed all 27 tests, including all three picture tests. Serial execution
  avoided the parallel run's GPU allocation failures.
- The final site build passed. Checked dist-site for server markers and
  key signatures. The browser client includes pairing controls. Vite
  refused direct .tune JSON, raw and PNG requests with HTTP 403.
- A direct export initially failed Wasm on /canopy/maxInstances when
  JavaScript rounded native usize::MAX. With that unlimited sentinel
  written at wasm32 width, the standalone bridge served an age 8, seed 5
  session to a paired HTTPS origin and refused an unknown one. Each
  payload family matched its family.json. Node loaded each with the
  packaged TreeEngine, requesting surface and foliage. Base, patch of
  /traits/form/shootMaxM to 1.04 and checkout to base produced 258, 151
  and 258 nodes respectively, each with one surface chunk.

## Browser and inbox

The cockpit browser showed the no-adapter card. Headless test:render
reported SKIP, and a separate Chromium Vulkan probe found NVIDIA Ampere
but failed vkCreateDevice with VK_ERROR_INITIALIZATION_FAILED. **Live
WebGPU rendering and capture fidelity are inconclusive.**

In a separate Chromium check with a test stage in place of the unavailable
renderer, inspected the Fit drawer at 1280×900 and 390×844. Paired with
the real Vite middleware and tune. Sent a note and a repository JPEG,
observed the text and PNG in refs, saw a shell patch in 191 ms and a
terminal reply, edited shootMaxM to 1.2 in Catalogue, observed 1.2 in the
export, then reverted and confirmed disk HEAD. Separately opened the
native sheet and checked that the uploaded reference, tree and parent
were visible. This exercises the terminal workflow manually. An unattended
external CLI agent and a deployed public site were not tested.

With test responses for OpenRouter and the same test stage, sign-in
returned via a separate tab. Five calls exercised dials, capture, patch,
capture and final response. The requests carried 1, 1, 2, 1 and 2 images.
The patch exported 1.07. Revert restored the initial step and disconnect
cleared the stored credential. No live provider account, billing or real
vision quality was tested.
