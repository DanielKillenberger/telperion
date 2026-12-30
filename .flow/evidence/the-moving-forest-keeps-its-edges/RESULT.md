# Motion in the canopy

29 Dec 2026. Browser WebGPU on the RTX 3080 at 2560 × 1440, 1×,
four samples, still air. On the original path a tracked pixel on a leaf
rim at (1468.37, 113.21) read 186.2, 194.4 and 165.6 in limited BT.709
luma on frames 23–25. That middle value exceeds the mean of its neighbours
by 18.49. Removing direct shadow left 18.49, removing transmission gave
21.10, omitting specular gave 18.04, drawing black silhouettes gave 30.62.
Cutting the leaf at each sample instead of the centre changed it to −1.94.
A repeat of the control gave 18.49. No previous picture, motion vectors
or sharpening enter this path.

Holding new page uploads and following the camera, frames 145–155 on the
original constant-speed leg gave these RMS changes that reversed within
one frame. All values are levels of limited-range luma.

| Check | Crown | Stems | Grass |
|---|---:|---:|---:|
| Live | 6.19 | 3.34 | 2.49 |
| Per-sample leaf cut | 5.82 | 3.22 | 2.43 |
| Four offset draws for comparison | 3.21 | 1.58 | 1.59 |
| Two closest adjacent samples added | 4.97 | 2.67 | 1.62 |

The original repeated with the same rounded results. These are diagnostic
controls. The fixed-time check on the eased turn is separate.

## Fixed outward turn, 30 Dec 2026

Use seconds 5–6 inclusive, 31 RGB24 browser pictures, 2560 × 1440 at
30 Hz. Use the quadratic path through the three creek keys at eye height
with the integrated sine velocity ramp over the outer fifth of each
six-second leg. Keep the wind at zero. The browser check takes the
uncompressed RGB from the same displayed frames, before any encoding.

`uv run scripts/check-forest-motion.py before.rgb after.rgb` estimates
forward and backward travel on a low-pass copy of the control, then
samples the unfiltered values of both runs on those same tracks. In
each triplet count only a change followed by its reversal, and only as
far as it reversed. The comparison includes quiet pixels. It rejects
inconsistent tracks and excludes the 16-pixel border. In a separate
synthetic pan the check read 0 on plain movement and 17.44 with a
one-frame flash. It refused a blank sequence and a frozen candidate.

| Draw | Crown | Stem bank | Grass |
|---|---:|---:|---:|
| Control, no new page uploads | 7.740 | 3.262 | 2.497 |
| 1.5 px footprint | 3.443 | 1.661 | 1.137 |
| 2 px footprint | 2.826 | 1.418 | 0.935 |
| Repeated control | 7.740 | 3.262 | 2.497 |
| Control with normal uploads | 7.7404 | 3.2582 | 2.4974 |
| Live change with normal uploads | 2.8278 | 1.4170 | 0.9354 |

The check followed 95.0%, 85.9% and 91.2% of the respective interiors.
The first four rows were isolated shader probes on the earlier browser
build. The last two used the startup build and the implemented change.
The two comparisons agree within 0.004 levels. This comparison cannot
resolve a smaller effect from the extra detail. The 1.5 px version
missed on stems. Both visibly softened the finest twigs and blades when
examined at rest. The selected two-pixel kernel eases in and out over
a third of a second. It reads the existing four graded samples in
linear display light. The only new allocation counted by the renderer
is the four-byte weight. No earlier image is retained.

The native edge test drew an abrupt black to white step. Two neighbouring
pixels became 137 and 225 in sRGB within one level at full weight, then
the edge returned to exact black and white. The ramp test covered 30,
60 and 120 Hz. Generation limits, shader validation and compile size passed.

## Cost on the moving page

The same six-second walk at 2560 × 1440, first fa297ce65 then bb5bfe23f.
One pair in a reserved slot. Count only intervals between drawn frames
and require one callback per timestamp. Measure the first-to-last GPU
pass separately at 180 poses with timestamp queries.

| Build | Page median / p95 | Page >20 ms | GPU median / p95 | Renderer peak | Browser GPU process peak |
|---|---:|---:|---:|---:|---:|
| Control | 16.7 / 16.8 ms | 3/357 (0.84%) | 15.407 / 16.330 ms | 1,308 MB | 1,618 MB |
| Moving resolve | 16.7 / 16.8 ms | 1/359 (0.28%) | 15.685 / 16.457 ms | 1,308 MB | 1,674 MB |

The driver figures sample the new browser GPU process every 50 ms
including startup, in decimal MB. The renderer column is its own high
water mark during the timestamp sweep. A single pair cannot attribute
the extra 56 MB in the driver to the filter. One-minute system load
fell from 17.9 through 13.9 to 10.6. Discarded an earlier page measurement
where manual warmups also scheduled callbacks. See FRICTION.md.

## When the camera stops

At 60 Hz, 30 frames at rest, a 0.09 radian eased yaw to frame 108, then
a hold through 167. In still air the largest mean absolute luma changes
between successive pictures after the turn were 0.345/255 on the fern
(1440,1190,350,245) and 0.277/255 on the grass (1750,1010,400,205).
Mean absolute Laplacian increased from 6.37 to 22.16 and from 5.01 to
17.60 over the 20 steps back to rest. Both held steady afterwards.
The filter only applies to a four-sample WebGPU forest at display size.
Larger backing images keep the Mitchell resolve.

With wind strength 0.44 and the camera fixed, advancing wind time
5–6 s at 30 Hz gave different branch movement on a second pass through
the same times. The wind retains state. For matched positions, reconstruct
the same kernel in linear light from each original 8-bit RGB picture.
That adds one earlier rounding compared to the GPU. Track each pass
on its own control.

| Wind history | Crown | Stems | Grass |
|---|---:|---:|---:|
| First | 5.383 → 2.157 | 0.891 → 0.529 | 0.541 → 0.394 |
| Repeat | 2.538 → 1.262 | 0.419 → 0.280 | 0.397 → 0.234 |

A separate GPU draw forced to full weight gave 1.620, 0.310 and 0.275
on the first tracks. This was a different wind history. The original change
kept a stationary camera sharp, so wind alone still exposed the
crown pulse. The moving-camera limits above are for still air.

## Repeating the browser check

The input to `tests/browser/forest-motion.mjs` is an already loaded
forest, as for `forest-capture.mjs`. It depends on the live route for
the creek loader, its ground-height function and the current stand.
The loader is external to this change. The stock growing valley alone
cannot reproduce these numbers. The input table, light and three keys
are in [creek.json](../the-landscape-is-a-forest-worth-filming-live-in-the-browser/creek.json).

Use a fresh 2560 × 1440 WebGPU page per run, four samples and no larger
backing picture. Settle at the end, middle, then start, and pause the
page loop. In the test page import the driver and call

```js
await captureForestTurn({
  canvas, renderer, nearWind, creek, groundAt, write,
  pose: setPageCamera,
  draw: drawOneTick,
});
```

Here `groundAt(x, z)` returns mesh height, `setPageCamera(eye, target)`
moves the page and renderer together, and `drawOneTick()` pumps pending
detail and returns the JSON stats of one draw. Omit both callbacks for
the fixed-detail control. The driver refuses pending detail and freezes
selection at the last warmup draw before tick 150. The original shader
probes above held new page uploads only. They did not lock tier selection. `write(rgb)` appends a Uint8Array to an empty
file in order. The driver fixes wind and camera times, warms the opening
for 42 draws, starts walking at outward tick 96 and reads ticks 150–180
once each without offsets. Each file has 342,835,200 bytes. Run the
comparison above on the old and new files. The paired originals were
captured before the reusable driver was extracted.

Review added checks for an unchanged view at a different target distance,
alternating pointer updates, reattaching the canvas and shifted reference
draws. A 34 ms hold bridges gaps between 30 Hz pointer updates on faster displays.
The two motion ramp tests, both generation guards, both compile-size
checks, shader validation and the three browser-helper unit cases passed.
The numbers above predate this hold. The revised native GPU check
passed. At the reviewed camera-only head the browser driver then drew
31 full pictures for each side of each comparison. With selection frozen,
RMS fell from 7.6838 to 2.7591, 3.2384 to 1.3904 and 2.4976 to 0.9361
in crown, stems and grass respectively. With normal uploads all six
numbers matched the original live pair above to four decimals.

## Standing in wind, 30 December

One stationary 2560 × 1440 browser draw at each of 180 instants supplied
all four widths. Wind strength 0.44, 42 warmup ticks and 60 ticks per
second. The comparison applied the separable kernels to the same graded
samples before encoding. The side weights were 0, 1/18, 0.184 and 0.25.
The middle weight in each axis is one minus twice the side weight.
The table gives tracked reversal RMS at 30 Hz and 60 Hz on three
420 × 240 crops, using the unfiltered tracks for every width.

| Pixels | Crown | Fern | Grass |
|---|---:|---:|---:|
| 0 | 5.713 / 4.020 | 0.862 / 0.527 | 0.597 / 0.368 |
| 1 | 4.392 / 3.151 | 0.735 / 0.459 | 0.514 / 0.324 |
| 1.5 | 2.714 / 2.049 | 0.582 / 0.383 | 0.412 / 0.272 |
| 2 | 2.294 / 1.766 | 0.547 / 0.366 | 0.389 / 0.261 |

The host chose 1.5 for wind alone. It keeps more separation between
fern tips than 2 and halves the 30 Hz crown error. The walking limits
use different crops and a moving camera in still air. The experiment
measures image quality only.
