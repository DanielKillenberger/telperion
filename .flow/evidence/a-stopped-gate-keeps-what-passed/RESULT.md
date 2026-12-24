# Result

Measured on the owner's desktop, 24 December 2026.

- **The race.** Under 48 busy loops on 32 threads, the old test failed in a run of 301 repeats, with `already_there` where it expected `running`. The new one passed all 1,001 repeats, at a load of 53.
- **`every_shader_parses_and_validates`** and the two `compile_size` tests take 0.5 s together, 35 s when the render crate has to compile.
- **`check:pins`** takes 110 s with everything to compile and 7 s warm, 1.4 GB at its peak. With one number changed by hand in `presets.generated.ts` it names that file and how to renew it.
