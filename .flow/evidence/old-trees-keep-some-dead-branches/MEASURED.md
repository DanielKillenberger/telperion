# What standing dead limbs cost (PR 1, 29 Dec 2026)

Seed 1, one build after another at 4 threads, the machine under a load of about 20. Two runs each; "before" is master at `b9e18ae60`. "Held" is what the grown tree takes as it waits between years.

| Tree | Row, years a cm | Growth, s | Build, s | Held, MB | Limbs drawn | Peak memory, MB |
|---|---|---|---|---|---|---|
| Scots pine 150 y | before | 4.6, 4.0 | 0.25, 0.18 | 2.48 | 22,917 | 48, 49 |
| | 0 | 3.6, 3.7 | 0.20, 0.22 | 2.48 | 22,917 | 51, 51 |
| | 4 | 4.1, 3.7 | 0.22, 0.22 | 3.06 | 23,140 | 51, 50 |
| | 8 | 4.2, 3.8 | 0.27, 0.27 | 3.54 | 23,404 | 48, 48 |
| Oregon white oak 200 y | before | 6.1, 6.1 | 0.99, 0.86 | 8.92 | 74,916 | 194, 194 |
| | 0 | 6.2, 6.1 | 0.86, 0.87 | 8.92 | 74,916 | 193, 194 |
| | 4 | 6.0, 6.0 | 0.92, 1.12 | 9.92 | 75,046 | 196, 196 |
| | 8 | 6.6, 6.8 | 0.99, 1.32 | 10.26 | 75,101 | 199, 199 |

At nought nothing is held and nothing is slower than the noise. At 8 the oak grew about 8 % longer in this run, and is held 15 % larger; the pine is held 43 % larger. The held sizes were taken again after the review, when each dead piece came to keep its yearly rings for a cut face (0.26 to 0.68 MB of them); in that later run, one build each under a load of 70, the oak grew no slower at 8 than at 0 (6.5 s against 9.0 s), so the times say only that the cost is within the noise of a busy machine.

# What was looked at (PR 1)

Stills on the card, seed 1, looked at by the builder; the pictures stay in `raw/stills/` on the machine that drew them.

- **Scots pine of 150 years at 0 and 4, beside two photographs of old Scots pines** (a pine on the Gotland coast, and iNaturalist 49151846). What fits: long bare curved limbs under the living crown, short stubs below them, ends that taper to a break. What does not: the real ones keep more fine side branching, and one has dead tops, which stay out. The colour is still that of living bark.
- **The same pine at 140 to 150 years, year by year.** Each dead limb stays where it was and shortens a little a year.
- **The same pine at the values 0 to 8.** Each step adds a little length to the limbs of the step before and some lower ones.
- **The white oak at 190, 210, 230 and 250 years at 3.** Its two lowest long dead limbs shorten to stout stubs over those 60 years. This is what was asked of the very thick limbs.
- **The silver birch of 70 years.** Almost nothing changes at 4 or 8: it gives up few limbs.

**A palm's dead fronds.** Their stalks stay green today because the shaders are told only that a piece is dead. The grower knows how long each frond has been dead (`foliage/rosette.rs`), so the share of time used up that PR 2 brings to the shaders can colour them by the same means. Read in the code, not tried.
