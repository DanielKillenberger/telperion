- 30 Dec 2026. Rebuilding the master baseline took 135 seconds, then the
  four views waited over a minute for the shared card. Keep the compiled
  comparison executable separate from the build command so edits can
  continue while it waits.
- 30 Dec 2026. The competition test file did not report a test in
  90 seconds with an older local Wasm build. Stopped that run. Build
  matching bindings before running the worker tests after a branch switch.
