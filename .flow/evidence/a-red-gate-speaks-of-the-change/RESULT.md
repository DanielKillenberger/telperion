# Result

Measured on the owner's desktop (Ryzen 9 5950X, 16 cores, 32 threads), 24 December 2026, on master `0976745bb` with this change.

## The first half's test run

`gate.run_rust` with all three Rust suites, 1,058 tests, four at once and rayon at 4, as a job of 8 GB, beside other people's jobs. The load is the desk's at the start and the end of the run.

| Clock | Processor seconds | Load |
|--:|--:|--:|
| 242 s | 984 | 18 to 14 |
| 200 s | 877 | 9 to 19 |
| 199 s | 868 | 19 to 16 |
| 202 s | 875 | 14 to 11 |

The median is 876; 1.25 times that, rounded up to the minute, is 1,140. The slowest run took 22 % longer on the clock than the fastest and 13 % more processor seconds: the desk's threads share cores, so a neighbour still slows the work itself. The run at 242 s was over the old limit and is 156 under the new one. No run was measured on an empty desk.

By the same rule the old limit would now be 300 s, not 240: the median on the clock is 201 s.

## Files that tests read

With the write in place, both tests in `scripts/place.test.mjs` fail: over a hundred writes of the same 8 MB (the test has since gone over to two sizes, 8 and 9 MB), a reader in another process saw 573 lengths, 0 among them. With the rename it saw one. The second test loads the site's build configuration 30 times, the step that wrote the file in the red run.

The render and Studio builds were run once each: their JavaScript glue and declarations came out byte for byte as before.

## The Worker's tests on a busy processor

`vitest run workers/mcp`, 36 tests, on one processor thread shared with 60 (6 runs) or 100 (20 runs) endless loops, half the runs each.

| | Runs | Runs with a failure |
|---|--:|--:|
| Before | 13 | 5 |
| After | 13 | 0 |

Before, five different tests failed over the runs, "hands the finished text back where it cannot file" among them.

## The size base, against GitHub

The new lookup, run on 24 December 2026 while the run of `e66899d6d` was still going:

| Pull request | Merged onto | Base before | Base now |
|---|---|---|---|
| #375 | `e66899d6` | `0976745b` | `e66899d6`, run unfinished |
| #374 | `fee588fe` | `0976745b` | `fee588fe`, run cancelled |

`three-light.js` is 36,148 bytes on both new bases, the size that was "+7.1 %" on the old one. From `615e6101`, whose run was cancelled before its package, the base is `fee588fe`, "1 commit before 615e6101".
