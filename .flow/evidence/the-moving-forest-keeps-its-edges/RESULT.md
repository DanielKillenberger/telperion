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

Holding detail fixed and following the camera, frames 145–155 on the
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
