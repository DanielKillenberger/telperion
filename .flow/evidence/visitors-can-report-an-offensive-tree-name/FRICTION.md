# Friction

- **30 Dec 2026, waiting for the site build.** The change is TypeScript and SQL only, but looking at the page in a fresh worktree needs the wasm core, renderer, exporter and maker built first: over ten minutes on a machine at load 20. A way to fetch the modules CI already built for the same inputs (`node scripts/ci-key.mjs modules`) would remove it.
- **30 Dec 2026, looking at the page.** The session browser has no WebGPU adapter, and the Studio shows only its help card without one, so a menu and a dialog could not be looked at there. The headless browser that can needs the shared card lock, where five other jobs were waiting: one lost attempt of a minute, then a queue. A session browser with a WebGPU adapter would remove it.
