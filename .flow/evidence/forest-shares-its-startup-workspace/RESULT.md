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
