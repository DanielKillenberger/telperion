# Static site verification, 12 Dec 2026

- Ran `npm run site:build`. Vite emitted all three HTML entries, the portrait and landscape workers and two fingerprinted Wasm assets under dist-site/. The hash of sorted SHA-256 sums of files under dist/ was identical before and after the site build.
- Served only dist-site/ with Python's static server on loopback. The MergeFoundry browser loaded eight portraits but returned no WebGPU adapter. Used headless Chromium with Vulkan for the WebGPU check. Studio rendered the default beech with 66,198 foliage instances.
- Both pre-gate guards passed with two tests each. Keep local browser captures and verification logs under raw/.
