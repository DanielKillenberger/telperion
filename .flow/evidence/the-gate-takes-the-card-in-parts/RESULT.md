# Result

## Measured on the owner's desktop (RTX 3080), 23 December 2026

Four threads, beside other people's jobs.

| Command | Whole run | What it ran |
|---|---|---|
| `telperion-heavy 8 --threads 4 -- python3 scripts/gate.py --full` | 12 minutes | everything but the drawing tests: 1,019 Rust tests, package check, core without geometry, node suite. All passed. Peak 5.5 GB |
| `python3 scripts/gate.py --device --full` | 32 and 22 minutes, 1,151 and 849 s of them test run | 592 render tests in 12 parts and 3 of the tuning harness |

**The budget.** The first command's Rust test run took 198, 189 and 178 s. Its limit is 1.25 times the median, rounded up to the minute: 240 s.

**The parts** ran for 201, 148, 110, 118, 72, 73, 69, 64, 69, 80, 119 and 28 s in the first run, and for 8 to 166 s in the second, whose shaders were already compiled. Together they may take 1,320 s: with the first command's 240 s that is the 1,560 s the gate had as one run. How busy the desktop is matters: the same three parts took 251 s once and 551 s another time.

**What fails.** On master `4e5777318` four drawing tests fail and three parts stay red: `lobe_shade` and `petal_white`, which #342 repairs, and `thinning` and `prefix_lod`, which wait for the cover of distant crowns. The gate names those parts and is not green.

## Changed after the measured runs

- The first runs used a flag `--no-device`. It is gone: the plain command is the first half. Without a flag the gate would otherwise have held 8 GB while its parts waited for the card.
- The question whether a card answers held the card for 72 s, all of it compiling. The parts now use the build the listing made, so nothing compiles while the card is held.
- The review asked for three things, all in: no run without the queue, the card asked again after the parts, and a time limit for the parts together.
- With the shared build the second command ran again: it skipped the ten green parts and ran only the three red ones, with the same tests in each.
