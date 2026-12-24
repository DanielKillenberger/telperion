# What is left after the second pull request (24 Dec 2026)

- The film's forest misses its bar: 11 % of pictures within 33.3 ms, 52 to 59 % with occlusion culling, not 99 %.
  Occlusion culling leaves holes beside near trunks in 21 pictures, so the owner decides on it. What else would help:
  1. Shoot steps of 32 and 128 triangles in the core, between 6, 64 and 480 (Norway spruce) or 256 (Scots pine). They
     are next, on a branch above `a-leaf-is-drawn-at-the-length-its-species-gives-it`.
  2. Lumen's probes 24 pixels apart in the film (92 % within 33.3 ms). The owner decides that from a still.
  3. The sun's own light pass, 4.4 ms or almost nothing for the same picture. Its cause is unknown.
- With those shoot steps, let the plugin choose the film's distant spruces instead of pinning them.
- The first picture after the film's cut takes 64 to 78 ms.
- The white band on the cherry's trunk is the sun's highlight in the film's bright light, no fault of the plugin. The
  setting is in the film's `RESULT.md`; the owner decides.
- `RESULT.md` here and in the film spec's folder have the numbers.
