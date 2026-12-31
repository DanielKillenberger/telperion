# Quiet measurements in progress

Both cold runs passed both exact tests. ci used 90.68 s elapsed,
216.19 s CPU and 137140 KiB of target disk. quick used 61.08 s,
93.55 s CPU and 884380 KiB. The first warm pair passed both tests
in 87.38 vs 11.57 s wall and 205.24 vs 12.49 s CPU.
The second quick run passed in 11.57 s, 12.45 CPU s. Two ci attempts
for that edit were interrupted by the host pressure monitor. Neither
is counted. The pair set and failure checks are incomplete.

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
