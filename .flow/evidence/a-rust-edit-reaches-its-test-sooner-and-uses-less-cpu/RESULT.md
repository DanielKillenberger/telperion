# A core edit through two passing tests

`cargo core-test` cut median elapsed time by **86.6%** and aggregate CPU
time by **93.8%** across three interleaved pairs. Neither range overlaps.
The 90% elapsed target was 8.64 s, still 2.93 s away. The quick profile
spent a median 7.86 s building and 3.66 s executing the tests, against
0.31 s executing under ci. Prefer it while editing with short filters.
Long growth runs can erase the build saving. This sample establishes
neither full-suite speed nor equivalence across all optimization levels.

| Warm run | ci wall s | quick wall s | ci CPU s | quick CPU s |
| --- | ---: | ---: | ---: | ---: |
| 1, ci first | 87.38 | 11.57 | 205.24 | 12.49 |
| 2, quick first | 86.02 | 11.57 | 200.54 | 12.45 |
| 3, ci first | 86.38 | 11.77 | 200.65 | 12.42 |
| Median | 86.38 | 11.57 | 200.65 | 12.45 |
| Range | 86.02–87.38 | 11.57–11.77 | 200.54–205.24 | 12.42–12.49 |

| Separate setup and storage costs | ci | quick |
| --- | ---: | ---: |
| Empty target through test completion, once each, ci first | 90.68 s | 61.08 s |
| Empty target CPU | 216.19 s | 93.55 s |
| Target after cold build | 134 MiB | 864 MiB |
| Target after warm edits | 134 MiB | 1,395–1,401 MiB |

Incremental code generation in 256 units and optimization level zero apply
to workspace code in the opt-in profile. Dependencies use level three.
Each cold and edited invocation reported compiling telperion-core, ran the
same two named tests, passed both, filtered 1,513 and ignored none.
Both profiles emitted the same three existing dead-code warnings.

Preflight showed 96% idle, no swap-out and zero memory PSI avg10.
One-minute load sampled every two seconds ranged from 2.74 to 6.46
during the comparison. Two partial ci attempts in pair 2 were excluded.
Consecutive swap-out samples stopped the first after 24 s and the next
after 60 s, when memory PSI avg10 reached 0.18%. Each restart restored
the previous coefficient before reapplying the edit. The completed ci
run started at 99% idle with zero PSI avg10. The interruption separated
the two halves of that pair. The other two pairs independently show
similar savings. One build at a time used CPUs 12–15 with sibling threads
reserved idle by the host.

In separate failure probes both commands rebuilt the crate and returned
101. Only `params::tests::age_round_trips_and_refuses_invalid_values` failed.
The growth test passed in each. Neither probe enters the timing comparison.

## Reproduction

Measured 31 Dec 2026 on the Ryzen 9 5950X Linux host (32 logical CPUs,
62.7 GiB RAM), Rust and Cargo 1.98.1, x86_64, LLVM 22.1.8. The isolated
copies used the Rust inputs at `9e7b38d01ef5d8d17a42035d235f2440093d98f0`
with the repository Cargo config from `037c09f62` discovered in the parent
directory. The later commits only record the trial. To repeat in a checkout
of the change, use a new directory under the checkout, with no external
target directory or profile overrides. In Bash from the root run

```bash
base=9e7b38d01ef5d8d17a42035d235f2440093d98f0
work=$(mktemp -d ./edit-test.XXXXXX)
for p in ci quick; do
  mkdir "$work/$p"
  git archive "$base" Cargo.toml Cargo.lock rust-toolchain.toml crates tests \
    .flow/evidence/{fn9/profiles,fn34/profiles,fn19/protocol}.json |
    tar -x -C "$work/$p"
done
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=1 RAYON_NUM_THREADS=4
tests=(-- --exact mesh::rigged_tests::growth_transition_tracks_survivors_without_changing_summer
       params::tests::age_round_trips_and_refuses_invalid_values)
baseline() {
  (cd "$work/ci" && time taskset -c 12-15 cargo test --profile ci -p telperion-core --lib "${tests[@]}")
}
candidate() {
  (cd "$work/quick" && time taskset -c 12-15 cargo core-test "${tests[@]}")
}
baseline && candidate
du -sk "$work"/*/target
for i in 1 2 3; do
  sed -i "s/AR1_PHI: f64 = [0-9.]*;/AR1_PHI: f64 = 0.45$i;/" \
    "$work"/*/crates/telperion-core/src/pipeline/grow/engine.rs
  if [[ $i == 2 ]]; then candidate && baseline; else baseline && candidate; fi
done
du -sk "$work"/*/target
```

Each edit changes the annual climate recurrence coefficient once, from
0.45 to 0.451, 0.452 and 0.453 in sequence. Use separate writable targets
and a populated Cargo registry. Cold means an absent target, with no attempt
to evict the OS file cache. The measurements used a Python parent pinned
with taskset, monotonic time from spawning Cargo to exit and the difference
in `os.times()` child user plus system seconds. The Bash timer above gives
the same measures for reproduction. Edits and disk sampling were outside
the timer. The tests check Japanese maple growth and mesh transitions
at ages 8 through 14 and age serialization and validation.

For the separate failure check, change the expected wire age from 12.25
to 12.5 in the copied test only, then check each exit code and failure name.

```bash
sed -i 's/assert_eq!(wire\["age"\], 12.25);/assert_eq!(wire["age"], 12.5);/' \
  "$work"/*/crates/telperion-core/src/params/tests.rs
candidate || echo "$?"
baseline || echo "$?"
```
