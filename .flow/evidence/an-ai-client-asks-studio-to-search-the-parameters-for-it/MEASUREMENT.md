# One solving step in a browser tab (R3), 28 Dec 2026

The maker's own solver was compiled to WebAssembly as a throwaway and run in a headless Chrome 159 tab on the owner's desk (32 threads), growing in 8 workers, each with its own memory. Eight is the limit for one builder here; more was not tried. The machine was not quiet (load 9 to 14 from other work), so times are upper readings.

The three runs repeat the first call of three recorded makings: quaking aspen from the silver birch and Norway spruce, blue spruce from the Norway spruce, English oak from the white oak and the lime.

| | birch (aspen) | spruce (blue) | oak (English) |
|---|---|---|---|
| nodes a tree, as read | 240,000 | 53,000, sparing | 176,000, sparing |
| one round, 32 trees | 2.1 to 3.1 s | 1.7 to 4.7 s | 5.2 to 9.1 s |
| first call (`start`) | 29 s, 3 rounds after the heats | 52 s, 19 rounds | 73 s, 3 rounds after the heats |
| a later call (`improve`) | 9 s, 3 rounds | 26 s, 10 rounds | 29 s, 5 rounds |
| most memory of one worker | 160 MB | 105 MB | 350 MB |
| the solver's own memory | 16 MB | 26 MB | 14 MB |

- With 4 workers the birch took 28 s and 9 s: the calls are bound by time, so fewer workers mean fewer trees tried, not a longer wait.
- The whole tab stood at 1.2 GB once, during the oak.
- 1.7 to 7.2 s of each run is the throwaway's own waste: it starts the solver again after every batch.

Wasm against native, one tree of a shipped preset, with 8 at once (native includes starting its process):

| | Wasm, speed build | Wasm, the site's size build | native |
|---|---|---|---|
| silver birch | 232 ms | 255 ms | 226 ms |
| Norway spruce, sparing | 450 ms | 507 ms | 513 ms |
| Oregon white oak | 87 ms | 98 ms | 89 ms |

All 53 to 55 measures of these three trees are equal to the last digit in both.

Sizes: the throwaway module is 2.2 MB in the site's build, 0.8 MB gzipped, core included. A start's sweep is about 580 KB, near 55 KB gzipped.

## What can be shared

- 14 files of `make/` and 5 beside it, about 4,000 lines, compiled for the page with three one-line changes: the clock in `solve.rs`, where `grown` comes from in `sweep.rs`, the generator's name in `measure.rs`. They are aims, alike, belief, causes, fit, free, moves, numbers, parts, solve, starts, sweep, tint, words; measure, sky, layers, rows, reply. Reading files in `starts.rs` compiles but fails in a page, and the texts of `belief`, `causes` and `tint` were compiled, not run.
- To be split: work, record, tools and mod (about 970 lines), which mix the steps with files, the card and the clock.
- Not for the page: apart, card, host, mcp, refit, room, views (about 1,030 lines).

## Not measured

Drawing the look in the page and its size as a picture, growing the full mesh of a heavy tree beside the workers, a tab in the background, a weaker computer, the relay's round trips, the AI's tokens.

## What a page without an AI pays (28 Dec 2026)

- The maker's own module (3.0 MB), its workers, starts, readings, guide and tool code are loaded when a live session starts, none before.
- The renderer draws the looks (`WebLook`) with the shaders and pipelines it already has: 26 KB of 5,123 KB more, 10 KB of 1,721 KB gzipped, built with and without it. A renderer of its own for the maker would be 5 MB more to load, so it stays in the one module. Nothing of it runs, and no memory is taken for it, before a look is drawn.
- A line that is lost is waited for five minutes; then the maker and what it holds are let go.
