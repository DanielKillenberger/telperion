# Result: directional-light-phototropism

A side-lit stem now leans toward the open side from year 1. Open-sky trees
keep their bytes. Measured 2026-12-13 on this branch against master
`3cc8b1823`, seed 1001 unless said, x in grower metres (+X is world +X).
Master then gained five pull requests, none under `pipeline/grow/`, and the
branch was rebased onto `c07614237`. There the eight digests, the `side_`
and `competition` tests with their prints, and the gate were run again; the
digests and the prints are the same. The timing and the alcove merge were
not repeated on the new base.

![The owner's alcove on the GPU, before over after](alcove-stills.jpg)

![The same wood in side elevation, before under after](alcove-elevation.jpg)

Both sheets show the owner's alcove on a local merge with fn-16 (below).
The first is six 640 px stills from the RTX 3080 through `telperion-heavy
--gpu`, ages 5, 8 and 12, the wall, the roof and a plumb line from the root
drawn in red; the renderer does not draw fn-16's solids. Its crown centres
are the table's (+0.007, +0.040, +0.157 m before; +0.054, +0.118, +0.266 m
after). The second is the live wood drawn on the CPU from the grown
segments, before in grey and after in green.

## The owner's alcove (local merge with fn-16, not this branch alone)

This branch merged into fn-16 `f9d370b14` in a scratch worktree,
uncommitted. The only conflict is fn-16's own with master, in `sinks.rs`'s
wake rule (`git merge-tree` names no other, and names the same one for
master alone). It was resolved by keeping master's line and fn-16's
comment, and nothing else was edited: the textual merge puts fn-16's loop
over its solids, and its open-sky test, inside `sky_beyond`, the one cast
the light beyond the lattice and the side signal both read.

The alcove (wall face at x = -1.5 m, roof 4.5 to 5.5 m up reaching
x = +1.5 m) then grows as follows. "Before" is an earlier build of this
branch on the same merge, whose side cast was a loop of its own, with the
solids left out of it: the side term is zero there, as on fn-16 with master.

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
`Memory { store: "wood strain", needed: 816 }` at `engine.rs:275`. It
failed the same on the "before" build, where the new term is zero. It is
fn-16's cut meeting master's wood strain store (#193):
`sag.rs` reserves `n - strain.len()` rows, and a cut leaves fewer segments
(68 here) than rows, so the subtraction wraps. That is fn-16's to answer
when it takes master. The other three pass, and the wall test's crowns
still move away (-0.37, -0.49, -0.69 m at seeds 1001, 42, 123).

## After fn-16 landed (13 Dec 2026)

fn-16 merged to master as #195 (`ae0ec1115`) and master was merged into
this branch at `2dc5c33bd` with no conflict and no edit to the law:
`sky_beyond` now holds fn-16's open-sky test and its loop over the solids.
The alcove is a test on this branch,
`a_beech_in_a_solid_alcove_leans_out_from_its_first_years`, on fn-16's
opaque `Occluder`s. It prints the table's numbers: stem tip +0.066, +0.121
and +0.197 m at ages 3, 4 and 5 (open +0.020, +0.041, +0.095; phototropism
0 +0.013, +0.022, +0.044), crown centre +0.012, +0.031, +0.054 m, signal
`[1, 0]` at the tip. fn-16's four `environment` tests pass here, the cut
test among them: it landed with the wood strain store answered. The wall
test's crowns move -0.37, -0.49 and -0.69 m as before. #198's
`PARAMETERS_REVISION` fingerprints the generated catalogue, so the one
changed parameter description moves it to `dceac1e635ed60c2`.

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
master and on the branch for all eight presets at their own seed and age,
at `3cc8b1823` and again at `c07614237`, where master's values are these too:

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

Time, open sky: the cast is not made; the signal is two divisions of zero.
Beside eight neighbours three metres off, 25 years, eight rounds interleaved
with master on a quiet desk. `competition_speed` takes the median of 12
runs and `side_light_speed` of 10; each cell is the median of the eight
rounds, least to most in brackets:

| probe, 25 years | master | branch |
|---|---|---|
| `competition_speed`, alone | 3.88 ms (3.79 to 4.02) | 3.91 ms (3.81 to 4.01) |
| `competition_speed`, eight neighbours | 5.09 ms (4.98 to 5.32) | 5.68 ms (5.51 to 5.83) |
| `side_light_speed` (ordinary), alone | 3.90 ms (3.8 to 4.3) | 4.00 ms (3.8 to 4.1) |
| `side_light_speed`, eight neighbours | 1.40 ms (1.3 to 1.4) | 1.50 ms (1.5 to 1.5) |

About 0.6 ms more over 25 years beside eight neighbours (12%, 24 µs a
year): nine rays times eight crowns at each live apex. Alone the difference
is inside the rounds' spread. The build that cast eight rays in a loop of
its own, skipping the zenith, ran 5.59 ms in the same rounds, so the shared
cast costs 0.09 ms. The desk drifts between sessions: an earlier one
measured master at 6.14 ms and the branch at 6.87 ms on the second row.

Wasm and the build without geometry are held by the gate's package check
and its `--no-default-features` step.

## Gate (not green on this desk)

`telperion-heavy 8 --threads 4 -- python3 scripts/gate.py --full` at
`d5ff8a6a8`, every suite run: 962 of 967 tests pass in 207 s. `rust-core`
and `rust-wasm` are green, as are the package check (4 s), the core without
geometry (20 s) and the node suite (56 s). `rust-render` is red on 5 tests,
each refused a device at `Gpu::request` with "Parent device is lost": four
heavy stills tests and `concurrent_request`, which asks for eight devices at
once. The same suite one test at a time passes 398 of 399, the one being
`concurrent_request`.

The render crate is not in this diff. The kernel log names the driver
(620.85.02): `NVRM: ... GspRmAlloc failed ... NV_ERR_STATE_IN_USE` and
`NV_ERR_NO_MEMORY` in bursts since 13:12, after another job held 9.6 of the
card's 10 GB; they continue with the card at 1.8 GB. Seven gate starts
across the afternoon failed on device refusals alone, a different count
each time (126, 48, 2, 17, 14, 5, 1). A green gate needs one run after the
driver is reset.

## Reproduce

    cargo test --profile ci -p telperion-core --lib side_
    cargo test --profile ci -p telperion-core --lib side_light_probe -- --ignored --nocapture
    cargo test --profile ci -p telperion-core --lib side_light_speed -- --ignored --nocapture
    cargo run --profile ci -p telperion-core --example artifact_digest -- <preset> | sha256sum
