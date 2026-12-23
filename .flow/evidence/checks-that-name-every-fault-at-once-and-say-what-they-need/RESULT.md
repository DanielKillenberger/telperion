# Checks that name every fault at once and say what they need: result

Base `origin/master` `7050f9883` (includes Pine #318 `e891707f2` with the 1,400,000 Wasm ceiling and Studio on a phone #317 `3786ef377`). Code head `a9b5a23e0797e7092e077ab17aae4e59d3b515f8`. 23 Dec 2026.

No generated tree, picture, parameter value, pin value, baseline, budget, ceiling, or check acceptance rule changed. Pine (#318) baselines in `crates/telperion-core/tests/retire_bit_identity.rs` and `docs/generation-limits-inventory.json` remain untouched.

## Red proofs (mutated on purpose, named failure captured, restored, re-verified green)

### R1 — `retire_bit_identity` names every differing species and hash at once

Mutated two hashes on `ordinary` (`curve`, `wood`) and two hashes on `yoshino-cherry` (`foliage`, `organ`) in `crates/telperion-core/tests/retire_bit_identity.rs`, ran `telperion-heavy 3 --threads 2 -- cargo test --profile ci -p telperion-core --test retire_bit_identity`, then restored.

Red output (exit 101, 6.75 s):

```text
thread 'all_12_presets_are_bit_identical_at_zero_fluting' (1334855) panicked at crates/telperion-core/tests/retire_bit_identity.rs:565:5:
retire_bit_identity baselines diverged (2 species):

ordinary:
  curve: was 0x0000000000000001, got 0x22963e24fa5cb7dd
  wood: was 0x0000000000000002, got 0x189175373285fb8b
    (
        "ordinary",
        0x22963e24fa5cb7dd,
        0x189175373285fb8b,
        0xfede1c4c4afb503c,
        0x0000000000000000,
        0x0ae3fdd755511435,
    ),

yoshino-cherry:
  foliage: was 0x0000000000000003, got 0xb5f126356db42d87
  organ: was 0x0000000000000004, got 0x1a671840ce13b258
    (
        "yoshino-cherry",
        0x86ca2c2ac7213cd0,
        0x0da080dadea6e234,
        0xb5f126356db42d87,
        0x1a671840ce13b258,
        0x164ca04471e24b0d,
    ),
```

Restored: passes (`ok     crates/telperion-core/tests/retire_bit_identity.rs`).

### R2 — `scripts/check-pins.mjs` checks all 4 pins without stopping or re-pinning

Command: `telperion-heavy 4 --threads 2 -- node scripts/check-pins.mjs` (`npm run check:pins`; measured 57.0 s, 795 MiB peak RSS).

Appended a stale marker to `docs/parameters.md` while keeping the mutated `retire_bit_identity.rs` hashes, ran `node scripts/check-pins.mjs`, verified the marker remained in `docs/parameters.md` (`grep -c` = `1`, proving it did not re-pin), then restored both files.

Red output (exit 1):

```text
ok     docs/generation-limits-inventory.json
STALE  docs/parameters.md and src/browser/parameters.generated.ts
...
docs/parameters.md is not what the catalogue renders; rerun this test with TELPERION_WRITE_REFERENCE=1
...
ok     crates/telperion-core/tests/catalogue_identity.rs
STALE  crates/telperion-core/tests/retire_bit_identity.rs
...
retire_bit_identity baselines diverged (2 species):
...
pins: 2 of 4 stale:
- docs/parameters.md and src/browser/parameters.generated.ts
  renew: TELPERION_WRITE_REFERENCE=1 cargo test --profile ci -p telperion-core --test parameter_reference
- crates/telperion-core/tests/retire_bit_identity.rs
  renew: paste the reported baseline tuple(s) into BASELINES in crates/telperion-core/tests/retire_bit_identity.rs
```

Restored output (exit 0):

```text
ok     docs/generation-limits-inventory.json
ok     docs/parameters.md and src/browser/parameters.generated.ts
ok     crates/telperion-core/tests/catalogue_identity.rs
ok     crates/telperion-core/tests/retire_bit_identity.rs
pins: all 4 current
```

Unit tests (`scripts/check-pins.test.mjs`): 5/5 passed (including 4×120 KB piped failure drain test).

### R3 — `npm run wasm:build` prints Wasm size, ceiling, and bytes left

Post-Pine output on `a9b5a23e0` (ceiling read from `scripts/artifact-budgets.json`):

```text
Built the Wasm; the family metadata was current.
dist/telperion.wasm: 1338203 bytes, ceiling 1400000 (61797 bytes left).
```

(Pre-Pine on `86204131d`: `dist/telperion.wasm: 1337409 bytes, ceiling 1338000 (591 bytes left).`)

### R4 & R5 — `scripts/gate.py` line buffering, atomic `failed-run`, target warning, unrun CI jobs

Disabled `stream.reconfigure(line_buffering=True)` in `scripts/gate.py`, ran `npx vitest run scripts/gate.test.mjs -t "flushes its own lines before a piped or redirected run dies mid-flight"`, then restored.

Red output (exit 1):

```text
FAIL  scripts/gate.test.mjs > the gate reruns only what a change can affect > flushes its own lines before a piped or redirected run dies mid-flight
AssertionError: expected '' to match /gate: rust-render runs, key /

- Expected:
/gate: rust-render runs, key /

+ Received:
""
```

Restored: `scripts/gate.test.mjs` 31/31 passed (covers line buffering on pipe and file redirect, writing `failed-run` atomically before parsing JUnit, warning when nextest targets differ from `x86_64-unknown-linux-gnu` via env or `.cargo/config.toml`, and printing unrun CI jobs at the end of a green run without executing them).

### R7 — CPU flower LOD triangle and draw-distance test

Doubled `deviation` in `crates/telperion-core/src/pipeline/foliage/bloom/petal.rs` (`2.0 * off(&positions, &petals)`), ran `telperion-heavy 3 --threads 2 -- cargo test --profile ci -p telperion-render --lib flower_lod_levels_state_their_triangles_and_draw_distances`, then restored.

Red output (exit 101, 0.01 s):

```text
thread 'select::frame::tests::flower_lod_levels_state_their_triangles_and_draw_distances' (1322248) panicked at crates/telperion-render/src/select/frame.rs:866:9:
yoshino-cherry flower LOD table failed:
yoshino-cherry L0 (26 tris): drawn from 14.02 m, past 7.10 m (draws 36-tri L1 out to 14.02 m)
yoshino-cherry L0 (26 tris, 1.07x placed): drawn from 15.00 m, past 7.67 m
yoshino-cherry L1 (36 tris): drawn from 7.12 m, past 4.80 m (draws 58-tri L2 out to 7.12 m)
yoshino-cherry L1 (36 tris, 1.07x placed): drawn from 7.61 m, past 5.18 m
yoshino-cherry L2 (58 tris): drawn from 3.41 m, past 2.40 m (draws 162-tri L3 out to 3.41 m)
yoshino-cherry L2 (58 tris, 1.07x placed): drawn from 3.65 m, past 2.59 m
yoshino-cherry L3: triangle count 162 != expected 188
yoshino-cherry L3 (162 tris): drawn from 1.77 m, past 0.95 m (draws 698-tri L4 out to 1.77 m)
yoshino-cherry L3 (162 tris, 1.07x placed): drawn from 1.90 m, past 1.03 m
...
telperion flower LOD table failed:
telperion L0 (26 tris): drawn from 173.39 m, past 87.00 m (draws 36-tri L1 out to 173.39 m)
...
laurelin flower LOD table failed:
laurelin L0 (30 tris): drawn from 371.59 m, past 187.00 m (draws 42-tri L1 out to 371.59 m)
...
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 412 filtered out; finished in 0.01s
```

Restored: `test select::frame::tests::flower_lod_levels_state_their_triangles_and_draw_distances ... ok` (0.02 s).

## Verification matrix (exact provenance)

1. **Local Linux gate on pre-merge `86204131d`** (`telperion-heavy 8 --threads 4 -- python3 scripts/gate.py`):
   - `package`: PASS (36 s, `dist/telperion.wasm: 1337409 bytes`, ceiling 1,338,000, 591 bytes left)
   - Nextest: 1,522 run, 1,517 passed, 5 failed (752 s against 1,560 s). All 5 failures are the known master GPU failures: `bark_resolution::grazing_trunks_agree_with_a_box_reduction_at_half_resolution`, `lobe_shade::a_lobe_s_face_keeps_its_light_and_its_underside_falls_into_shade`, `petal_white::a_white_petal_draws_near_white_at_the_whole_tree_view`, `prefix_lod::crown_coverage_is_preserved_across_prefixes`, `thinning::a_crown_of_small_leaves_draws_fewer_and_covers_the_same`.
   - `core without geometry`: PASS (88 s)
   - `node`: PASS (71/71 files, 777/777 tests + `tsc --noEmit`, 184 s)
2. **Local Linux gate on merged `a9b5a23e0797e7092e077ab17aae4e59d3b515f8`** (`telperion-heavy 8 --threads 4 -- python3 scripts/gate.py`, waited 43 min in queue `01:17:27`–`02:01:17` before running):
   - `package`: PASS (34 s, `dist/telperion.wasm: 1338203 bytes, ceiling 1400000 (61797 bytes left).`)
   - Nextest: `Summary [682.121s] 1527 tests run: 1522 passed, 5 failed, 71 skipped` (683 s against 1,560 s). Only the exact same 5 known master GPU failures (`bark_resolution`, `lobe_shade`, `petal_white`, `prefix_lod`, `thinning`); `rust-core`, `rust-wasm`, `rust-tune` green with receipts written.
   - `core without geometry`: PASS (201 passed, 0 failed, 4 ignored, 73 s)
   - `node`: PASS (73/73 files, 792/792 tests + `tsc --noEmit`, 125 s)
   - Exit status: 1 (`gate: failed: rust-render` from those 5 known master GPU failures; the unrun-CI list prints only after a green run and is tested in `scripts/gate.test.mjs`).
3. **MacBook gate on merged `a9b5a23e0797e7092e077ab17aae4e59d3b515f8`** (`scripts/gate.py --full`, 596 s, run by coordinating host):
   - Rust: 1,521 run, 1,508 passed, 13 failed (all 13 render failures master has on macOS), 71 ignored.
   - `package`: PASS (`telperion.wasm` 1,337,435 of 1,400,000 bytes). `core without geometry`: 201 passed.
   - `node`: 789 passed, 2 failed (both also on master on macOS; gate stopped before typecheck, which CI ran).
   - Observed working on macOS: unenforced memory-limit warning named, gate lines stream to logs as they happen, `check:pins` 4 current, missing `npm` named.
4. **Native FFI & C++ harness (`tests.yml`, job `ffi`) on `a9b5a23e0`:**
   - `cargo test --profile ci -p telperion-materials --all-features`: 14 passed, 0 failed (0.47 s)
   - `cargo build --profile ci -p telperion-ffi` + `cargo test --profile ci -p telperion-ffi`: 18 unit + 1 integration (`stalk_parity`) passed, 0 failed
   - `g++ -std=c++17 -Wall -Wextra -Werror ... ffi_smoke.cpp` + `./target/ci/ffi_smoke`: `[7/7] Teardown OK. All C++ FFI smoke assertions PASSED.`
   - `python3 -m py_compile scripts/fetch-swissalti3d.py && python3 -m unittest -v scripts/test_fetch_swissalti3d.py`: 8/8 OK
5. **Site build & Studio GLB export verification on `a9b5a23e0`:**
   - `npm run site:build && npm run studio:export:verify`: `Studio GLB Export & Colliders Verification PASSED` (15 browser GLBs validated with `gltf-validator` — 0 errors, 0 warnings — and Three.js `GLTFLoader` + joint motion checks).
6. **GitHub Actions CI on PR #319 (`a9b5a23e0`):** 14/14 checks green (`bindings`, `core 1/4`–`4/4`, `core without geometry`, `fmt`, `native FFI & C++ harness`, `node`, `package`, `receipts`, `render`, `rust-receipts`, `wasm`).

## R8 changed assertions (17 sites across 6 files)

- `crates/telperion-core/src/params/tests.rs` (9 assertions + `diff_json` unit test incl. container/null mismatch)
- `crates/telperion-core/src/catalogue/mount.rs` (1 assertion)
- `crates/telperion-core/tests/material_detail.rs` (1 assertion)
- `crates/telperion-core/tests/walk_ends.rs` (1 assertion)
- `crates/telperion-tune/tests/promote.rs` (3 assertions, helper in `crates/telperion-tune/tests/common/mod.rs`)
- `crates/telperion-tune/tests/fit.rs` (2 assertions, helper in `crates/telperion-tune/tests/common/mod.rs`)

## R10 cherry `FRICTION.md` dispositions (all 16 entries)

1. `19:10` Flower crossing count (>90 s) — Out of scope per Boundaries (not a permanent check; `views.rs` already has bounding-sphere reject).
2. `19:40` Four parameter pin places — Fixed by **R2** (`scripts/check-pins.mjs` / `npm run check:pins`).
3. `19:55` `retire_bit_identity` stops at first differing hash — Fixed by **R1**.
4. `20:00` Preset/JSON assertions dump whole families on one line — Fixed by **R8** (17 sites across 6 files).
5. `20:20` Flower LOD error pushed 848-tri level out to 4 m — Fixed by **R7**.
6. `20:55` Petal face-on view — Already resolved in #316 (`views.rs` takes a `face` shot); no change needed here.
7. `21:00` Chat browser without WebGPU adapter — Out of scope per Boundaries.
8. `21:10` Copied Unreal project loads plugin twice without rebuild — Fixed by **R6** (`docs/unreal-qa.md`).
9. `21:15` Shared desk queue wait at 8 GB vs 4 GB — Operational machine scheduling; **R2** states its 4 GB / 2-thread size beside the command.
10. `21:40` Wasm module headroom hidden until package check — Fixed by **R3** (`scripts/build-wasm.mjs`).
11. `21:45` Unreal test project flower audit time — Out of scope per Boundaries.
12. `21:52` Petal outline pushed 378-tri level from 1.6 to 3 m — Fixed by **R7**.
13. `22:20` Live landscape check killed silently at 5 GB — Fixed by **R6** (`docs/gpu-tests.md`).
14. `22:40` `/tmp` memory disk full from another project — Out of scope per Boundaries (machine matter).
15. `23:10` Growth-limit guard failed twice after longer suites — Fixed by **R9** (`AGENTS.md`).
16. `23:31` `gate.py` died with buffered stdout lost — Fixed by **R4** (and **R5** for non-enforced memory limit warning).
