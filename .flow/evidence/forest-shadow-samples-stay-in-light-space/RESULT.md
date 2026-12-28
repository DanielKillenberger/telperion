# Soft shadows at the bend

28 Dec 2026. In headless Chromium on an RTX 3080, the landscape drew 64 engine-grown trees with 16 near trees after their asynchronous arrivals. The shaded eye moved from (35.559, 3.43, 65) at (−0.145, 0, 0.083716) metres per second, heading 186°, up 1.8 m over 12 m, for 48 poses at 24 Hz in still air. Sun 185° at 13° elevation. Read uncompressed RGBA8 canvas pixels.

On base `92cfa5f7b`, changing just the three near-filter angles to 0.37 removed the fine dots. At 720p the mean absolute difference of a pixel from its four neighbours’ mean fell from 7.26 to 4.00 on a lit patch of ground plants and from 7.94 to 6.70 in the canopy. Use display luma (0.2126, 0.7152, 0.0722), frames 1–47, crops (30, 645)–(190, 720) and (300, 140)–(460, 215) excluding the right and bottom endpoints and a one-pixel rim. The 1440p image still shows uneven shading on some large ground leaves. No corresponding steps stood out on soil or trunks.

The compiled shared version matched the fixed-angle experiment byte for byte in all 48 shaded frames and the first 1440p still. A second view at (30.6561, 3.23891, 57), heading 210°, rise 0.4 m over 12 m, sun 202° at 13°, same motion, also matched for 48 frames each at 720p with wind off and with wind strength 0.44. These checks preceded the move to `cd3bf95b8`. The four changed source files are identical to those tested. This is a comparison to the intended fixed-angle output, not to the old screen-space pattern.

Average whole-frame change in the shade barely moved, from 6.013 to 6.010. Leaf edges need separate work. No speed claim on a shared host.
