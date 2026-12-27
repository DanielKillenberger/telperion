# Result: a first visit never holds the browser

Measured 27 Dec 2026 with `tests/browser/first-visit.mjs`: headless Chromium, fresh profile, empty driver cache, RTX 3080. "Other tab" is the longest wait of a second tab for the GPU process every tab shares; "page" is the longest task on the page's own thread. Each row is one run of each side; the machine did other work meanwhile, so compare within a row.

| Page | Other tab, master → fix | Page, master → fix | Tree seen, master → fix | Programs made synchronously |
|---|---|---|---|---|
| Home, load about 50 | 3.65 → 0.55 s | 0.23 → 0.25 s | 15.0 → 12.0 s | 0 → 0 of 39 |
| Landscape, load about 50 | 42.96 → 0.71 s | 0.41 → 0.56 s | none in 60 s → 29.0 s | 71 → 0 of 82 |
| Grove, load about 50 | 30.51 → 0.72 s | 2.82 → 3.25 s | 41.5 → 23.6 s | 56 → 0 of 67 |
| Landscape, load about 14 | 20.60 → 0.24 s | 0.18 → 0.20 s | 30.3 → 10.1 s | 71 → 0 of 82 |
| Landscape of 64 trees until all are grown, load about 14 | 17.71 → 0.20 s | 0.15 → 0.21 s | 24.8 → 27.0 s (all grown) | 71 → 0 of 82 |
| Home on two cores, two runs | 4.60, 5.88 → 0.53, 1.01 s | 0.63, 0.69 → 1.00, 0.70 s | | 0 → 0 of 39 |

## The picture

Canvas pixels, master against the fix, wind and camera held: home 0, Yoshino cherry 0 of 451,516, Grove 0, Landscape 0 of 921,600 differ. Master against itself differs in 3 pixels of the Landscape and none elsewhere.

## One home visit that failed

With the review's fixes in, home passed 21 of 22 visits. One showed no tree in 60 s, though all 39 programs were asked for and the other tab waited 1.06 s at most. In that minute the kernel log has the graphics driver out of memory (`NV_ERR_NO_MEMORY`, 01:40:11) while another program shared the card. That fits, and it is not proven: the test did not yet say what the page showed. It does now. The visit was not reproduced after a rebuild, from a cold dev server or in 18 plain repeats.

## Not tested

- An integrated GPU, Windows and macOS.
- `npm run test:landscape` is inconclusive: it timed out at 180 s on master and on the fix alike, on the loaded machine.
