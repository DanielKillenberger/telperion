**Consecutive repeats, 30 December 2026.** After 20 minutes of load
above 12, take the exclusive card lock for three new browser processes.
Load stayed high. These are card timestamps. The desktop remained
active. Graphics clock and temperature went from 1230 MHz and 50.16 °C
to 1965 MHz and 56.78 °C. The desktop compositor showed work at exit.
Only the test browser newly appeared in the graphics process list.
Two samples without executable names matched exiting test processes.

| Run | Load | GPU median / p95 ms | Over 20 ms | Driver / renderer MB | Reversals |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1 | 16.1–17.2 | 17.014 / 18.872 | 3 of 391 | 1619 / 1269 | 81 |
| 2 | 16.8–18.7 | 16.911 / 18.737 | 1 of 391 | 1605 / 1259 | 81 |
| 3 | 18.7–21.7 | 16.931 / 18.804 | 2 of 391 | 1619 / 1269 | 81 |

The middle median was 16.931 ms with a 0.102 ms range. The tail meets
the 5% requirement. The median misses 16.7 by 0.231 ms and the new
headroom goal by 1.431 ms. Peak memory exceeds 1500 MB by 119 MB.
Reversals compare with 6250 at four samples and 12 px and 7325 at
four samples with the current grouping. The host accepted the two
motion comparisons and asked for five separately measurable changes.
Begin with one sample with history, omit leaf depth, derive the ribbon
from its shoot section, split groups at 12 pixels, then hold alternate
near shadows during a slow walk and reduce the mirror. Keep native
resolution, phone settings and one shared renderer. Check a flatter
specimen and another sun angle before judging the ribbon.

Nine output buffers of 29.16 to 49.27 MB retain their high-water
capacities. Eight groups keep tessellation for a narrow view margin
and there is one moving set. A distant tree keeps its source and its
view-dependent geometry, without a separate complete close mesh.
Vertices occupy 44 bytes. Three floats for position, three for normal
including relief and strip bits, two chart coordinates, signed or
encoded radius, a tree word and a limb/sky/age/hinge word. A curve
point occupies 32 bytes including five floats for centre, radius and
arc length, four 23-bit octahedral components for two axes and 5 bits
of sky. The point buffers also hold twig and directory records.

## Shared renderer

Use the same stand and the same offscreen moving replay for each step.
The harness supplies the cached stand, wind time, camera, readback and
timestamps. It replaces no shader or rendering command. Each run has
391 measured frames at 2560 × 1440 with the 75° turn and wind at 0.44.
All single runs during development are provisional. Driver peaks include
the browser. Card times exclude any wait for the card.

| Change | Load | Median / p95 ms | Over 20 ms | Peak MB | Reversals |
| --- | ---: | ---: | ---: | ---: | ---: |
| History, original grouping | 10.9–12.2 | 16.416 / 17.491 | 0 | 1584 | 131 |
