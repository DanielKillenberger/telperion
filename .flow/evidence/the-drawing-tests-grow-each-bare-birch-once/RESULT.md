# Drawing one bare birch twice

31 Dec 2026. Baseline `f71ba57a590eec596196930fa46218acebb71bde`, test change
`d8f6f9e9fa4dbb41d9b19248395021e8fd2a0c3c`. The two changed operations
took less time. Neither whole test showed a clear change in total processor
or elapsed time across three pairs.

## Matched trials

05:31–05:40 CET on the host after #625 released the card, at least 7,441 MiB
free before each process. Each test ran alone by exact name in a fresh
`cargo test --profile ci -p telperion-render --lib --no-run` binary with
the gate's drawing environment and four-thread settings. No instrumentation
in these binaries. Each pair ran original then candidate, reversed for the
middle pair. Linux wait4 supplied user plus system time and peak RSS.
Elapsed time includes startup and polling at 10 ms intervals.

| Test | CPU seconds, median (range) | Elapsed seconds, median (range) | Peak KiB by trial |
|---|---|---|---|
| Walk original | 15.767 (13.912–15.865) | 17.432 (15.381–17.665) | 505364, 483076, 532684 |
| Walk changed | 14.820 (12.414–15.970) | 16.732 (14.009–18.275) | 490584, 503188, 482120 |
| Glide original | 29.806 (29.786–30.472) | 36.291 (36.169–36.499) | 1595492, 1617416, 1599260 |
| Glide changed | 30.224 (29.583–30.391) | 36.312 (35.842–36.330) | 1529000, 1575396, 1603228 |

All assertions passed. Walk user CPU fell from 8.305–8.717 to 7.368–8.027 s.
System time varied from 5.045 to 7.943 s. Glide median CPU rose by 0.417 s
inside the observed spread. Maximum RSS fell by 29,496 KiB and 14,188 KiB
respectively, with overlapping ranges. Glide trial 3 rose by 3,968 KiB.
Every glide exceeded 1 GiB on both builds. Walk and hawthorn stayed below.
The initial baseline glide passed in 35.82 s at 1,577,456 KiB before the
measurement script stopped at 1 GiB without recording CPU. It is excluded
from paired statistics. All focused processes inherited GATE_MIB unset.
GitHub's nextest action sets 1024 MiB. The local gate runner defaults to
4096 MiB. These focused binaries ran directly and recorded RSS independently.
The live endpoint and comparison images hold RGB triples of f64 per pixel
in both lit and black views. No allocation profile attributes the peak.

## Exact comparison

A separate instrumented pair per test ran the same assertions. At each
`stood` a streaming Rust DefaultHasher covered the Debug representation of
mesh, family, placement, policy and scene. At each `lit_by` readback two
checksums covered camera, screen, scale, scene, diagnostic mode, detail
settings and blends, then all RGBA bytes. Ordered records matched line for
line, including measurement bits before rounding. No raw images saved.
These SHA-256 values identify the matching newline-joined records.

- Bare walk — 48 placements, 1,536 readbacks, 384 steps (distance, cover,
  light, spread, RGB), 24 normalized series and the survey with means,
  worst and kept. `10e7f731203b59314ab9c1755233367e30aa167a23ea4d297cb6f9995f0a45b7`
- Glide — 25 placements, 380 readbacks, 100 comparisons including endpoint
  covers, ratios and distance from near, and 60 means.
  `29c5b651f58ba6b883dc45f5bf364e86b9f253bc596f7b4d465d7e5731cd60a5`
- Hawthorn — 2 placements, 144 readbacks and 36 steps.
  `bf241f59d393158bd05d0ba9c472dab17dd4e13ed8ec0a3e30f757d9c7f69797`

The same probes summed elapsed time inside mesh growth and the glide
denominator separately. Seeds 1–24 at age 15 took 1.289 s for 48 growths
and 0.652 s for 24. Each forest owns its own copy before runs below 14 mm
are shortened for the second placement. Both forests still draw at each
of 16 distances. Glide reduced 80,643,120 pixel pairs in 100 denominator
calls (107.4 ms), then 16,128,624 in 20 (23.2 ms). Each blend still
draws and measures its own numerator, coverage and close-up comparison.
Probe peak KiB original → changed was 492276 → 507920 for walk,
1604272 → 1552664 for glide and 526016 → 525788 for hawthorn.

## Checks

Both Rust guards passed three checks each, with one existing helper ignored
in each. rustfmt and git diff --check passed.

On 31 Dec 2026 at 08:23–08:33 CET both guards passed again on
`3f95efb0b68f38d75ff5d61738015b2898bb25f9`. With 7,558 MiB free at
preflight and GATE_MIB unset, unchanged `python3 scripts/gate.py` ran
all 14 parts, 775 passed, exit 0. It reported 822 s summed across parts
and 759 of 1,020 processor seconds. Walk ran in 25.372 s and glide in
40.739 s under the gate's concurrency. No comparison against a different
branch, release claim or assignment of gate headroom to this change
follows from that run. The subsequent documentation commit changes no
test input.
