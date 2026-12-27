# Old limbs hang by their load

One law (`bend_year`, `grow/sag.rs`): what a year adds to a limb's load bends the wood that is there to bear it and stays; the new ring turns the limb back towards its own pitch. It replaces the relaxing creep, the shade opening, `limbLift` and `limbSettleYears`.

## Measured, 27 Dec 2026, against `cad524af3`

| Norway spruce, mean of seeds 1, 5, 9 | 12 y | 25 y | 40 y | 80 y |
|---|---|---|---|---|
| Height, today / new, m | 4.17 / 4.18 | 9.6 / 10.3 | 14.9 / 15.6 | 28.7 / 28.2 |
| Width, m | 2.94 / 2.94 | 6.2 / 7.5 | 9.5 / 9.6 | 12.8 / 10.6 |
| Leaf, m2 | 45 / 33 | 245 / 296 | 560 / 694 | 1479 / 1459 |

- Growing time, one thread, best of 14, machine busy (load 20 to 30), today / new in ms: spruce 12 y 3.2 / 2.6, 40 y 208 / 261, 80 y 1,497 / 1,705; birch 40 y 30 / 45; oak 80 y 137 / 152.
- Wasm by the package's flags, today / new: 1,972,014 / 1,971,592 bytes; gzip 713,941 / 713,554.
- Trunk lean at 40 years, share of height, mean of 12 seeds, at a reaction strain of 0 / 700 / 2,000: oak 24 / 18 / 12 %, beech 15 / 20 / 5 %, maple 29 / 19 / 17 %.

## Open

- 21 core tests are red (925 of 948 green in the last whole run, two of the red ones mended since). Four are digests of grown trees. The others are named in the hand-over; pins wait until the shade of neighbours is in, since they move again then.
- A spruce of seed 1 still lies in a mat at 12 years.
- At most 3 twigs in some 19,000 a year leap round a shoot that tips over from plumb.
