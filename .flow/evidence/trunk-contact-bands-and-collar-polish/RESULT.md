# Base investigation, 17 December 2026

On omarchy at ef5b4b354 the ignored fillets::junctions test in umbellate_crown_release_gallery (ci profile, RTX 3080 asserted) passed and produced 48 PNGs at 1024². Set JUNCTION_DIR to the absolute raw/before path. The test renders both sides of the largest primary bough and whole and distant views. Local paths are in raw/PNG-PATHS.txt.

[Diagnostic sheet](diagnostic.jpg) shows base, socket disabled, and amplified absolute difference across each row. Rows are Laurelin left bare, Madagascar 07 distant and Telperion left bare. [Lower collar](channel.jpg) is the 480 × 436 crop at (120,288) in Telperion. The right column is a diagnostic only. The second run used a disposable copy of the same gallery executable with the embedded socket_contact return expression replaced by a space-padded return of 0.0. Production files are untouched.

| Base vs disabled, RGB 0–255 | Crop at x,y | Mean absolute change | Max |
|---|---|---:|---:|
| Telperion left bare | 120×240 at 300,784 | 8.97 | 32 |
| Laurelin left bare | 160×120 at 500,80 | 3.65 | 36 |
| Madagascar 07 distant | 130×440 at 442,435 | 0 | 0 |

The legends show hard horizontal bars across the grooves and vertical strips ending at ring edges. Disabling contact clears those bars and the abrupt end of the dark channel at Telperion’s lower collar. It also removes wanted crevice shade, so it is unsuitable as a fix. The Madagascar 07 belly shows a dark bulge that does not respond to this ablation. The #266 retained distant PNG shows a narrower crown than the current gallery. The old result records 15,689 runs and the present gallery reports 20,198. No reproduction of a socket-caused band on this distant trunk.

One initial build each measured Telperion 1,769.8 ms (1,430 collars) and Laurelin 1,556.6 ms (686 collars). These samples confirm the workload only. Paired performance and final verification are pending.
