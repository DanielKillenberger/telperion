# Result

Measured on the owner's desktop, 24 December 2026.

- **The race.** Under 48 busy loops on 32 threads, the old test failed in a run of 301 repeats, with `already_there` where it expected `running`. The new one passed all 1,001 repeats, at a load of 53.
- **`every_shader_parses_and_validates`** and the two `compile_size` tests take 0.5 s together, 35 s when the render crate has to compile.
- **`check:pins`** takes 110 s with everything to compile and 7 s warm, 1.4 GB at its peak. With one number changed by hand in `presets.generated.ts` it names that file and how to renew it.
- **`npm run test:landscape`** passes, exit 0, with no console error and no limit changed (24 December, load 7 to 9). A first run on a busier desk had no console error either, but failed its frame-time limit: 83.3 ms at the 95th percentile while a tree grew, against 55 ms. So the check still needs a quiet card.
- **The detached command.** With a base that does not exist, its log ends with the reason and `gate: exit 1`.
