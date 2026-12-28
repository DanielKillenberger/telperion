# Friction

- 28 Dec 2026: writing a red test for the shared bark under WebGPURenderer took seven runs, about 20 minutes. The fault shows only between materials three.js gives one key, and the key holds more than a reader expects: whether a mesh takes a shadow is in it, and the test's stage set that for its first tree alone. A line in `docs/gpu-tests.md` naming what the key holds would have saved it.
- 28 Dec 2026: `npm run test:three -- <name>` builds and tests on software WebGL for one to two minutes to draw one new picture, since every part of a page is drawn each time. A way to name one part would have saved about ten minutes in all.
