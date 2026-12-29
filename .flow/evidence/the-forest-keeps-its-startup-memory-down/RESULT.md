# Forest startup memory

29 December 2026. Compare the renderer from #550 with the two allocation
changes, then with the same changes and the first draw held until placement.
The control uses the same browser binary as the earlier matched walks at
`c5c9ec752`. The only production difference to the stack base `2c2a7496e`
is a shader comment.

## Browser

Fresh headless Chromium with hardware WebGPU for each row. Four samples
at 2560 × 1440. Replay the same local 153 packed trees in the same order,
place 34 ferns, visit the three poses for close detail, then move for six
seconds. Repeat 180 evenly spaced positions with card timestamps. After
60 more draws, check that no close requests or uploads remain. Compare
unscaled RGB readback at the opening, midpoint and end after settling.

Decimal MB. Sample the new browser graphics process through the driver
every 50 ms. Before and moving are peak samples before and during the
two moves. Rest is the median over 590 ms afterwards. Renderer counts
are separate and exclude the browser canvas. Placement includes the
local load through compaction. It excludes the walk preparation and the
time to grow or download a forest. These are loaded runs, not a quiet
speed comparison.

| Start | Load range | Placed s | Before | Moving | Rest | Renderer at rest | GPU median ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Control | 14–18 | 8.96 | 2340 | 1938 | 1875 | 1451 | 15.45 |
| Both allocations | 18–20 | 9.52 | 1687 | 1701 | 1695 | 1411 | 15.44 |
| Also hold the still | 17–21 | 12.29 | 1656 | 1590 | 1607 | 1308 | 15.63 |
| Control, batch after empty frame | 17–22 | 10.44 | 2102 | 2074 | 2085 | 1651 | 15.58 |
| Both allocations, same batch | 13–17 | 8.25 | 1979 | 1951 | 1905 | 1615 | 15.35 |

In the last pair the probe allowed an empty first frame and held the
following draws until 1.8 s after placement to reproduce a slow pipeline
start. Both ran under the same lock. The final page prevents that empty
frame. Every row gave identical RGB at all three poses, 33,177,600 bytes
per row. Page medians were 16.7 ms with 4/361, 0/361, 1/361, 14/358
and 12/361 intervals over 20 ms. The first launch that held the still
took longer, including 7.31 s instead of 5.22 s
in the reload loop. The wider 1,500 MB driver goal remains open.

### Low-load repeat

One paired start under one lock at the same resolution. Measured busy
CPU equivalents over two seconds before, between and after were 0, 1 and 2
rounded to the nearest whole CPU. One-minute load was 11.83 at entry
and 10.11 at the end.

| Seconds from navigation except where noted | Control | Final |
| --- | ---: | ---: |
| Renderer ready | 1.026 | 1.060 |
| Reload loop duration | 4.292 | 4.276 |
| Placement complete | 7.283 | 7.500 |
| First successful draw with 153 placed | 7.399 | 7.917 |

The 3.33 s placement difference did not repeat. The first full draw was
still 0.52 s later. This includes the first frame's work after placement.
The control also drew an empty frame at 1.055 s. The final page held
the still. A single pair does not establish the spread. These times do
not include subsequent close refinements or prove cold network loading.

## Why the first draw matters

On the control, delaying the first draw until placement or until four
close arrivals gave 1,328 MB at rest in both cases. With the original
start the first draw had zero trees. That arms the arrival fade for every
tree placed later. A tree advances by 0.08 per draw. When many arrive
between draws they share a large fade batch. The selector retains that
output even after the batch is idle. Fading trees also use the near wood
output before the distant trees enter their standing groups. Its capacity
stays allocated. The earlier pair differed by 152 MB of wood and 48 MB
of leaves. The tree order was unchanged.

The page now waits for placement with the still visible. A stand growing
year by year begins at the first saplings. Its next year depends on the
first draw. The steady and fading wood already share output. Shrinking
that live output would need a replacement, binding updates and matching
capacity feedback. Dropping idle fade leaf buffers would require fresh
allocation on the next arrival. Neither change is included.

## Checks

The generation guard, shader validation, compile size, selector vocabulary
check, browser build, TypeScript and 16 competition and tour tests passed.
The earlier depth omission predated fine wood coverage. Both outputs now
read the same scene depths for coverage. Only the final depth write differs.

Nine hardware drawing checks passed. They cover the first frame and
an abrupt turn, reserved and dynamic material arrays, streaming reuse,
compaction, coverage through both outputs, overlays and resolution.

In the live browser a 390 × 844 viewport first reported four saplings
with the still up. The small stand showed growth and reached eight
trees and 391 steps. A resize to 375 × 812, pause, movement and resume
took close uploads from four to eight. Orbiting the Studio beech changed
the canvas. Both pages reported no browser errors. The smaller viewport
runs on a desktop GPU. This checks interaction and streaming, not a
phone's hardware or the full 256-tree browser gate.

## First review

The public timed and untimed paths now request depth on every platform.
The private canvas paths alone can omit it when there is no overlay.
The hardware test drew into a kept target with fresh external depth,
then drew a plane at depth 0.9999. The sky admitted it and the floor
occluded it. The Studio beech changed on orbit in the browser.

The benchmark waits for at most 20 seconds of silence across the stand.
With one worker request deliberately withheld, the phone viewport showed
five of eight trees, named the missing birch, oak and beech by seed,
and recorded zero benchmark frames. The desktop probe also recorded
zero frames and showed the partial stand. The missing list is expandable
to leave room for the view. The annual eight-tree check reached 391
steps, resized, paused and resumed.

Seventeen tour and competition tests passed, including a timer test with
out-of-order arrivals and late replies. TypeScript, the generation guard,
shader validation, compile size and the WebAssembly build passed.
