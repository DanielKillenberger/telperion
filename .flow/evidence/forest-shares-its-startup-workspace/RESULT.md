# Shared forest allocations · 30 December 2026

Compared with 7000c2a55 on the same card. A temporary native test used
the standing-group test's clearing (128 young birches and one old oak),
the landscape scene row, no full-detail slots and the same fixed camera
with target x at −22, 0, 18 and 40 metres. At each pose it drew twelve
times at 1280 × 720 and read back RGBA. Master used a caller depth
attachment. The proposed path used the browser forest's colour-only
output. All four comparisons matched every byte (14,745,600 bytes).
This isolates the renderer. It does not exercise the live page.

- The waiting-group test turned 70 degrees in one-degree steps, confirmed
  that the workspace grew, and compared the final image to a fresh stand.
  The abrupt turn test checked wood counters on each first draw. Both passed.
- The streaming test compared reserved and unreserved renderers on the
  same fade frame, including reuse after clear. Eight trees held three
  bark and two leaf layers throughout (55,924,040 bytes). An unannounced
  fourth bark still loaded. The existing release and reuse test passed.
- The colour-only path removes the spare four-sample 32-bit depth
  attachment, 58,982,400 bytes at 2560 × 1440. A batch of bark layers
  reuses two 1024² RGBA16F maps. These are resource sizes. Neither
  driver peaks nor frame times were measured on this split.

The host runs the full drawing gate and live landscape check before merge.

## Review and repeatable checks

S1 reproduced with two separately grown eight-year birches. One had a
single blade and one had five leaflets along a 10 cm rachis. Both announced
the same raw blade. The reservation grew from 22,369,616 to 33,554,424
bytes during admission. The new test requires two live leaf layers and
no change to the reservation. The reservation distinguishes effective
shape inputs before the meshes exist. Distinct plans that eventually
produce identical leaves can hold a spare layer. The atlas still shares
the baked layer by actual anatomy.

The separate canvas, overlay and caller resolve test and paired program
check passed. The two landscape loader tests use explicit Wasm setup so
each also runs in isolation. Both passed with the local bindings. The
whole competition file had been stopped without a result.
