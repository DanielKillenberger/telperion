# What standing dead limbs cost (PR 1, 29 Dec 2026)

Seed 1, one build after another at 4 threads, the machine under a load of about 20. Two runs each; "before" is master at `b9e18ae60`. "Held" is what the grown tree takes as it waits between years.

| Tree | Row, years a cm | Growth, s | Build, s | Held, MB | Limbs drawn | Peak memory, MB |
|---|---|---|---|---|---|---|
| Scots pine 150 y | before | 4.6, 4.0 | 0.25, 0.18 | 2.48 | 22,917 | 48, 49 |
| | 0 | 3.6, 3.7 | 0.20, 0.22 | 2.48 | 22,917 | 51, 51 |
| | 4 | 4.1, 3.7 | 0.22, 0.22 | 2.80 | 23,140 | 51, 50 |
| | 8 | 4.2, 3.8 | 0.27, 0.27 | 3.08 | 23,404 | 48, 48 |
| Oregon white oak 200 y | before | 6.1, 6.1 | 0.99, 0.86 | 8.92 | 74,916 | 194, 194 |
| | 0 | 6.2, 6.1 | 0.86, 0.87 | 8.92 | 74,916 | 193, 194 |
| | 4 | 6.0, 6.0 | 0.92, 1.12 | 9.39 | 75,046 | 196, 196 |
| | 8 | 6.6, 6.8 | 0.99, 1.32 | 9.58 | 75,101 | 199, 199 |

At nought nothing is held and nothing is slower than the noise. At 8 the oak grows about 8 % longer and is held 7 % larger.
