# Result: directional-light-phototropism

A side-lit stem now leans toward the open side from year 1. Open-sky trees
keep their bytes. Measured 2026-12-13 on this branch against master
`3cc8b1823`, seed 1001 unless said, x in grower metres (+X is world +X).

![The owner's alcove, before over after](alcove-elevation.jpg)

The sheet is a side elevation of the live wood, drawn on the CPU from the
grown segments, of the owner's alcove on a local merge with fn-16 (below).
No GPU still was rendered: the RTX 3080 held 9.6 of 10 GB for another job
(`nvidia-smi`, 13:33), and `telperion-heavy --gpu` does not admit a job
then. No software Vulkan adapter is installed.

## The owner's alcove (local merge with fn-16, not this branch alone)

This branch's code merged into fn-16 `f9d370b14` in a scratch worktree,
uncommitted. The only conflict is fn-16's own with master, in
`sinks.rs`'s wake rule (`git merge-tree` names no other). The build then
stops:

    error[E0027]: pattern does not mention field `occluders`
       --> crates/telperion-core/src/pipeline/grow/light.rs:488

With `occluders` added to that pattern, to the open-sky test and to the ray
loop, the alcove (wall face at x = -1.5 m, roof 4.5 to 5.5 m up reaching
x = +1.5 m) grows as follows. "Before" is the same merge with the solids
left out of the ray loop, which is fn-16 on master today.

| European beech | age 1 | 2 | 3 | 4 | 5 | 8 | 10 | 12 |
|---|---|---|---|---|---|---|---|---|
| stem tip x, before | +0.001 | +0.004 | +0.013 | +0.031 | +0.069 | +0.151 | +0.181 | +0.194 |
| stem tip x, after | +0.005 | +0.020 | +0.066 | +0.121 | +0.197 | +0.333 | +0.377 | +0.403 |
| crown centre x, before | +0.000 | -0.000 | -0.001 | +0.003 | +0.007 | +0.040 | +0.082 | +0.157 |
| crown centre x, after | +0.001 | +0.004 | +0.012 | +0.031 | +0.054 | +0.118 | +0.169 | +0.266 |
| height, before / after | 0.62 / 0.62 | 0.79 / 0.79 | 1.09 / 1.08 | 1.37 / 1.37 | 1.67 / 1.65 | 2.33 / 2.27 | 2.67 / 2.63 | 3.15 / 3.06 |

The "before" crown centres at ages 1 to 3 are the owner's 0.000 to -0.001 m.
At age 5 the oak's stem tip moves from +0.158 to +0.332 m and the date
palm's from -0.001 to +0.042 m. The signal at the stem tip is `[1, 0]`
through age 9 and `[0.67, 0]` once the tip clears one more ray.

One of fn-16's four `environment` tests fails on that merge,
`occluder_and_cut_scenario_repeats_bit_for_bit`, with
`Memory { store: "wood strain", needed: 816 }` at `engine.rs:275`. It fails
the same with the solids left out of the side rays, where the new term is
zero. It is fn-16's cut meeting master's wood strain store (#193):
`sag.rs` reserves `n - strain.len()` rows, and a cut leaves fewer segments
(68 here) than rows, so the subtraction wraps. That is fn-16's to answer
when it takes master. The other three pass, and the wall test's crowns
still move away (-0.37, -0.49, -0.69 m at seeds 1001, 42, 123).

## This branch alone: a spheroid neighbour (`side_light_probe`)

The test slab shuts the same six rays as the alcove. Stem tip x at age 5:

| preset | open sky | side-lit, master | side-lit, branch |
|---|---|---|---|
| european-beech | +0.095 | +0.190 | +0.206 |
| oregon-white-oak | +0.159 | +0.326 | +0.306 |
| silver-birch | +0.057 | +0.039 | +0.042 |
| norway-spruce | +0.002 | +0.001 | +0.001 |
| date-palm | -0.011 | -0.009 | +0.042 |
| ordinary | +0.057 | +0.054 | +0.058 |

Master already leans the branched presets here through `gap`, which a solid
does not have and a palm does not read. Beech at ages 3, 4, 5: side-lit
+0.069, +0.127, +0.206; open +0.020, +0.041, +0.095; `phototropism` 0 under
the same slab +0.013, +0.022, +0.044; slab mirrored -0.044, -0.083, -0.117.
Palm: side-lit +0.007, +0.019, +0.042; open -0.002, -0.011, -0.011.
A branch turns to the signal by the share of its light seeking that
`phototropism` adds: 0.64 for the beech, Telperion and Laurelin, 0.60 oak,
0.58 ordinary, 0.54 birch, 0.10 spruce, and 1 for a stem. At `phototropism`
0 the share is 0 and every shoot turns to master's sum exactly
(`no_shoot_of_a_tree_that_does_not_seek_light_reads_its_side`, red with the
share left out: 1.701 against 0.701).
The birch and the ordinary tree grow 0.4 to 0.5 m in these years under a
third of the light, too little length to turn on; the spruce's
`phototropism` is 0.02.

## Open sky: byte-identical

`artifact_digest` (skeleton, element, wood, leaves, field) is the same on
master and on the branch for all eight presets at their own seed and age:

| preset | sha256, first 16 | age: height m, crown radius m, leaf area m², light nodes |
|---|---|---|
| ordinary | c7b6e489d91972e8 | 40: 12.37, 3.33, 142.7, 10,080 |
| oregon-white-oak | 698ebb8da14e21d2 | 40: 15.19, 4.37, 182.5, 22,680 |
| norway-spruce | e1957533115b5012 | 40: 14.99, 3.04, 489.6, 8,381 |
| european-beech | 01fed50684190cf0 | 40: 12.81, 4.74, 516.4, 18,225 |
| silver-birch | 5d666664564d5c12 | 40: 19.15, 2.96, 181.4, 11,988 |
| date-palm | 30b3ab904b842c83 | 40: 16.36, 0.32, 118.0, 1,440 |
| telperion | 7b06db3ba4ae3faa | 82: 21.61, 8.52, 1528.8, 100,204 |
| laurelin | ac17309b3a69398a | 80: 21.21, 8.34, 1495.2, 98,072 |

The figures are the branch's (`side_light_probe`, seed 1001); master's
follow from the equal digests and were not measured apart. With equal
bytes an open-sky still would be the same picture, so none was taken.

## Trees with neighbours change (existing competition tests' own prints)

| | master | branch | `gap` removed (rejected) |
|---|---|---|---|
| sapling 4 m from an adult, crown shift, seeds 1001/42/123 | -0.218 / -0.278 / -0.216 | -0.248 / -0.330 / -0.267 | -0.214 / -0.279 / -0.215 |
| two peers 2 m apart, added separation | 0.232 / 0.259 / 0.255 | 0.231 / 0.266 / 0.260 | 0.177 / 0.186 / 0.219, test fails |

The rejected column was measured before a branch's share was added.

## Cost

Memory: `LightField` has no new field and `side_light` allocates nothing,
so a light node costs what it did. The rejected stored direction would cost
8 bytes a node as two `f32` (12 as three, 2 as two `i8`): 0.8 MB on
Telperion's 100,204 nodes, 1.5 MB on the 200-year oak's 185,976. That oak
grows on the branch, grower alone, in 3.0 s with 0.03 GiB peak resident.

Time, open sky: the cast returns before any arithmetic. Beside eight
neighbours three metres off, 25 years. `competition_speed` takes the median
of 12 runs, here over eight rounds interleaved with master;
`side_light_speed` the median of 10 runs, over three rounds:

| probe, 25 years | master | branch |
|---|---|---|
| `competition_speed`, alone, median of rounds (least to most) | 4.69 ms (4.56 to 5.56) | 4.74 ms (4.59 to 5.14) |
| `competition_speed`, eight neighbours | 6.14 ms (6.00 to 7.36) | 6.87 ms (6.62 to 7.44) |
| `side_light_speed` (ordinary), alone, three rounds | 4.4 / 4.5 / 4.5 ms | 4.5 / 4.5 / 4.5 ms |
| `side_light_speed`, eight neighbours | 1.5 / 1.5 / 1.6 ms | 1.7 / 1.7 / 1.6 ms |

About 0.7 ms more over 25 years beside eight neighbours (12%, 29 µs a
year): eight rays times eight crowns at each live apex. Alone the 0.05 ms
is inside the rounds' spread. An earlier session measured the second row at
6.14 to 6.65 ms against 6.62 to 7.19 ms; the desk drifts by about 0.2 ms
between sessions. A branch's share costs nothing measurable: the build
without it ran 6.86 ms in the same eight rounds. The zenith ray leans to no
side and is skipped; cast as well it cost about 0.3 ms more.

Wasm and the build without geometry are held by the gate's package check
and its `--no-default-features` step.

## Reproduce

    cargo test --profile ci -p telperion-core --lib side_
    cargo test --profile ci -p telperion-core --lib side_light_probe -- --ignored --nocapture
    cargo test --profile ci -p telperion-core --lib side_light_speed -- --ignored --nocapture
    cargo run --profile ci -p telperion-core --example artifact_digest -- <preset> | sha256sum
