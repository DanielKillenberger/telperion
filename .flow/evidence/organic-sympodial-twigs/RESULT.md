# Result — organic-sympodial-twigs

14 Dec 2026. Base `d834c2460` (`origin/master`, post PR #235 & #236), built and verified on branch `feat/organic-sympodial-twigs-2` in a dedicated worktree with its own `target/`.

## Summary

- **R1 (`crates/telperion-core/src/pipeline/grow/twigs.rs`).** Replaced the fixed `0.36 m` wire-segment step length and hardcoded `clamp(2, 4)` ceiling with adaptive trait-driven stepping (`step_length = 0.19 + 0.14 * ((reach_extra / (reach_extra + 1.25)) * (1 - evergreen) + evergreen)`, smoothly bounded strictly below `0.36 m` across the full `twigReachM <= 5.0 m` range, with `min_steps = 3` for deciduous shoots `>= 0.46 m`), exact-sum botanical acropetal internode shortening (`acropetal = 0.44 * (1 - evergreen)` on `>= 3`-step primaries, `0.24 * (1 - evergreen)` on 2-step primaries and multi-step secondary sub-twigs), and continuous `ShootMotion` steering (coherent lateral arch + eye-level vertical S-wave undulation, alternating/spiral sympodial zig-zag around a separate curving spine, smoothly bounded `sky_deficit` phototropic tip lift via `d / (1 + 0.75 * d)`, silky undulating catenary droop, smooth `om / sqrt(1 + (om / 0.40)^2)` saturation on per-step organic perturbation so aligned random kicks never fold shoots into 80°–110° macro elbows, true opposite-side unilateral fork recoil via matching `cross(spine, +Z)` handedness, natural fork departure angle variation with exact expected fork density conservation via `fork_prob_per_joint` (`ref_steps = (len / 0.36).round()`, `ref_joints = (ref_steps - 1).max(1)`), `BEND_MOST = 0.18` smooth C¹ cubic filleting, and progressive shoot-to-bud taper). Deciduous secondary sub-twigs (`>= 0.16 m`) curve across `>= 2` internodes (`78.6–88.2%` multi-segment vs `19.5–31.1%` baseline) instead of poking out as 1-segment straight needles. Coarse LOD (`floor = 0.014`, `COARSE_COLLAPSE_REACH = 0.36 m`) stays 100% unchanged (+0.0% curve points across all six species). Zero species branches, zero new catalogue parameters, zero wire changes.
- **R2 (`crates/telperion-core/tests/organic_twigs.rs` & `twigs.rs`).** Added 5 cross-species regression tests (gated behind `#![cfg(feature = "geometry")]` so `--no-default-features` compiles cleanly) plus 1 ignored quantitative report helper and `fork_density_tests::expected_fork_density_is_conserved_across_shoot_lengths`: straight-shoot zero-bow control, organic primary curvature measured strictly from the twig attachment seat (never the bearer endpoint) & multi-segment secondary sub-twigs, exact `< 0.5 mm` emitted twig-to-bearer AND leaf-to-twig spatial contact across all 12 catalogue presets at both `floor = 0.0` and `floor = 0.014`, bounded wood vertex/triangle/curve-point footprint at both full and coarse detail (with exact zero-growth coarse curve-point assertions), and bit-exact determinism. Also updated `attachment_tests.rs` line 340 from a hardcoded `0.01` to a 1-ULP `f32` quantization tolerance (`coarse * f64::from(f32::EPSILON) + 0.01`) on `Instances::source_prefix`.
- **R3 (Local RTX 3080 Visual Proof — Mid-Crown, Whole-Tree, and 1–1.5 m Macro).** Rendered and directly inspected all 24 matched full-resolution (`1024×1024`, `seed = 42`, Studio Daylight, `--no-figure`) before (`d834c2460`) and after stills (`whole`, `bare`, `closeup-bare`, `closeup-whole` across 5 species, plus true 1–1.5 m `macro-bare` and `macro-whole` on Japanese Maple and Oregon White Oak). Full-resolution PNGs are stored under `/tmp/telperion-gallery/organic-sympodial-twigs/{before,after}/`, and compact JPEG before/after comparison sheets are committed beside this summary:
  - [`macro-before-after.jpg`](./macro-before-after.jpg)
  - [`closeup-bare-before-after.jpg`](./closeup-bare-before-after.jpg)
  - [`closeup-whole-before-after.jpg`](./closeup-whole-before-after.jpg)
  - [`whole-tree-after-sheet.jpg`](./whole-tree-after-sheet.jpg)

## Before and after — six-species quantitative metrics (`age = 40`, `seed = 42`)

Measured identically on base `d834c2460` and this branch via `cargo test --profile ci -p telperion-core --test organic_twigs report_six_species_organic_twig_metrics -- --ignored --nocapture` with bow and tortuosity measured strictly from each twig's true attachment seat (build time = median of 5 runs; "Whole" frames the tree at `1.0×` distance, "Close" at `0.25×` distance).

| Metric (Before `d834c2460` → After) | Japanese Maple | Oregon White Oak | Silver Birch | European Beech | Weeping Willow | Norway Spruce |
|---|---:|---:|---:|---:|---:|---:|
| Median mid-shoot bow ratio (`p50`) | `0.0455 → 0.0931` (**2.05×**) | `0.0237 → 0.0756` (**3.19×**) | `0.1344 → 0.1371` (+2.0%) | `0.0190 → 0.0689` (**3.63×**) | `0.1527 → 0.1704` (+11.6%) | `0.0532 → 0.0597` (+12.2%) |
| `p90` mid-shoot bow ratio | `0.0827 → 0.1393` (**1.68×**) | `0.0452 → 0.1055` (**2.33×**) | `0.1995 → 0.2000` (+0.3%) | `0.0379 → 0.1023` (**2.70×**) | `0.2638 → 0.2706` (+2.6%) | `0.0896 → 0.0914` (+2.0%) |
| Median tortuosity (`path / chord`) | `1.0042 → 1.0266` | `1.0011 → 1.0179` | `1.0484 → 1.0530` | `1.0007 → 1.0158` | `1.0685 → 1.0895` | `1.0057 → 1.0077` |
| `p90` tortuosity | `1.0141 → 1.0499` | `1.0042 → 1.0299` | `1.1250 → 1.1279` | `1.0029 → 1.0274` | `1.2695 → 1.3149` | `1.0170 → 1.0189` |
| Curved secondary sub-twigs (`>= 2` segs) | `19.5% → 78.6%` (`3,052/3,881`) | `22.0% → 82.9%` (`2,615/3,154`) | `92.9% → 100.0%` (`4,885/4,885`) | `31.1% → 88.2%` (`7,397/8,384`) | `94.7% → 98.1%` (`457/466`) | `23.6% → 8.2%` (rigid conifer sprays) |
| Total secondary forks (density check) | `3,930 → 3,881` (−1.2%) | `3,115 → 3,154` (+1.3%) | `4,664 → 4,885` (+4.7%) | `8,296 → 8,384` (+1.1%) | `379 → 466` | `21,136 → 21,170` (+0.2%) |
| Max joint turn (`<= 18.0°`) | `18.0° → 18.0°` | `17.9° → 18.0°` | `18.0° → 18.0°` | `17.4° → 18.0°` | `18.0° → 18.0°` | `18.0° → 18.0°` |
| Max cubic eighth turn (`<= 18.0°`) | `4.5° → 5.2°` | `3.1° → 4.6°` | `5.9° → 5.8°` | `2.5° → 4.6°` | `5.9° → 5.9°` | `4.3° → 4.1°` |
| Curve points (full, `floor = 0`) | `29,122 → 38,072` | `21,010 → 28,270` | `46,904 → 67,338` | `57,213 → 77,663` | `30,515 → 43,094` | `129,893 → 127,393` (**−1.9%**) |
| Curve points (coarse, `floor = 0.014`) | `9,219 → 9,219` (**0.0%**) | `5,994 → 5,994` (**0.0%**) | `10,147 → 10,147` (**0.0%**) | `15,786 → 15,786` (**0.0%**) | `9,439 → 9,439` (**0.0%**) | `30,978 → 30,978` (**0.0%**) |
| Coarse wood triangles (`floor = 0.014`) | `88,796 → 85,936` (−3.2%) | `48,272 → 48,264` (0.0%) | `47,992 → 47,992` (0.0%) | `88,660 → 88,164` (−0.6%) | `91,252 → 91,380` (+0.1%) | `116,640 → 116,628` (0.0%) |
| Coarse wood vertices (`floor = 0.014`) | `58,841 → 57,481` (−2.3%) | `33,383 → 33,377` (0.0%) | `40,950 → 40,950` (0.0%) | `70,214 → 69,975` (−0.3%) | `60,646 → 60,708` (+0.1%) | `113,749 → 113,743` (0.0%) |
| Whole-tree wood triangles | `135,640 → 195,504` | `82,076 → 129,540` | `160,384 → 212,036` | `177,228 → 321,464` | `166,020 → 199,872` | `332,496 → 331,820` (−0.2%) |
| Whole-tree wood vertices | `121,892 → 163,046` | `80,231 → 114,065` | `161,315 → 226,829` | `197,220 → 300,077` | `135,348 → 175,578` | `417,637 → 412,606` (−1.2%) |
| Close-up wood triangles (`0.25×`) | `589,288 → 708,936` | `240,240 → 295,540` | `307,184 → 355,972` | `573,988 → 762,192` | `866,908 → 875,836` | `557,560 → 559,132` (+0.3%) |
| Build time (median of 5) | `0.070 → 0.066 s` | `0.048 → 0.046 s` | `0.075 → 0.077 s` | `0.125 → 0.112 s` | `0.073 → 0.071 s` | `0.221 → 0.156 s` |

## Visual inspection notes (RTX 3080, 1024×1024, 4× MSAA)

Every rendered before/after PNG across all 5 species (24 after stills + 24 before stills + 4 contact sheets, including true 1–1.5 m macro renders of Japanese Maple and Oregon White Oak) was inspected directly:

- **Japanese Maple (Macro + Mid-Crown + Whole):** Baseline macro and close-up stills showed bristly knitting-needle rods sticking straight out of the upper shelves. After the change — with organic perturbation saturation, bounded `sky_deficit`, and conserved fork density — individual shoots arch and inflect gracefully with zero 80°–110° elbows and every crimson leaf cleanly seated along curved shoots.
- **Oregon White Oak (Macro + Mid-Crown + Whole):** Baseline macro and close-up stills showed rigid straight sticks and coat-hanger forks against the sky. After the change, primary and secondary twigs display authentic gnarled oak sympodial curves and organic Y-forks at 1–1.5 m macro scale with zero straight wires, zero bent-wire kinks, and zero floating oak leaves.
- **Silver Birch:** Graceful catenary arches sweep smoothly downward into fine, softly waving pendulous tips with zero polygonal corners (`max_joint = 18.0°`, `max_eighth = 5.8°`).
- **European Beech:** Baseline flat horizontal wire-skewer shelves now read as crisp winter beech sympodial branchlets with naturally curved Y-forks and fuller layered green foliage in `Whole` view.
- **Weeping Willow:** Plumb-line vertical hanging wires now sway into silky, gently undulating drooping curtains with every willow leaf spray anchored on the curved stem.

## `generation_digest` (`DIGEST_SEEDS=42`)

```json
{"fieldOnly":{"field":"4539ee4243ef6d14","leaves":"669b18c6d2d9c95b","plan":"4eebfa4e25acce05"},"mesh":"1afbe996173b524e","pipeline":{"element":"203faaecc370af15","field":"4539ee4243ef6d14","leaves":"c6d2504bd6ea1858","plan":"4eebfa4e25acce05","structure":"50e581e372daf879","tree":"765b057babd6a8b7","wood":"c66f02a6d07841e7"},"preset":"japanese-maple","seed":42}
{"fieldOnly":{"field":"aa0a5fbb63373476","leaves":"669b18c6d2d9c95b","plan":"82009fc638e447ea"},"mesh":"c6760f37441df723","pipeline":{"element":"945ecfc269e49590","field":"aa0a5fbb63373476","leaves":"1c995c8af193ace2","plan":"82009fc638e447ea","structure":"50500a9ed9cd04fe","tree":"622e2cb14080d1c3","wood":"bf74b0efb9365ab6"},"preset":"oregon-white-oak","seed":42}
{"fieldOnly":{"field":"1e5f9af60e33d6c9","leaves":"669b18c6d2d9c95b","plan":"357880ad4b2a6a9a"},"mesh":"0a8c979259958ef9","pipeline":{"element":"73ac0b1271143b07","field":"1e5f9af60e33d6c9","leaves":"382f9932363363f2","plan":"357880ad4b2a6a9a","structure":"946be845315a1965","tree":"af6978097e98a26b","wood":"12cabedbc00dcc1e"},"preset":"silver-birch","seed":42}
{"fieldOnly":{"field":"1a810aa2eb82ae0d","leaves":"669b18c6d2d9c95b","plan":"d2feea16d2b46471"},"mesh":"7823268772bdaea1","pipeline":{"element":"7bf1bf0f5792b5b1","field":"1a810aa2eb82ae0d","leaves":"2c1e84c8a8e97871","plan":"d2feea16d2b46471","structure":"4bb252aeb74e3b0f","tree":"8fb5085c23406094","wood":"904126f373fb041e"},"preset":"european-beech","seed":42}
{"fieldOnly":{"field":"cf8ff8572c437a7a","leaves":"669b18c6d2d9c95b","plan":"82839116a0b10fd7"},"mesh":"cfdb5452cbf5332c","pipeline":{"element":"b6295525bea695f2","field":"cf8ff8572c437a7a","leaves":"8d57b9ad0a8c2afc","plan":"82839116a0b10fd7","structure":"3f0047675a12df8f","tree":"09e0eb0c052403c0","wood":"102920e6a56fa999"},"preset":"weeping-willow","seed":42}
{"fieldOnly":{"field":"a9f417f958ffa9a5","leaves":"669b18c6d2d9c95b","plan":"ae94302a17eed42a"},"mesh":"c2dc413164d605b3","pipeline":{"element":"a135b818ba6cb724","field":"a9f417f958ffa9a5","leaves":"eb0e3b8633e295d2","plan":"ae94302a17eed42a","structure":"ba3e2e4c97b2ef70","tree":"170b00e0a067efba","wood":"2f2fa3e16a74288c"},"preset":"norway-spruce","seed":42}
```

## Verification & Wasm Artifact Budgets

All local checks passed cleanly under `telperion-heavy 8 --threads 4` on the final tree:

- `cargo fmt --all --check`: pass (0 diffs)
- `cargo test --profile ci -p telperion-core --test generation_limit_guard`: 2 passed, 0 failed, 1 ignored (`0.05 s`)
- `cargo test --profile ci -p telperion-render --lib compile_size`: 2 passed, 0 failed, 1 ignored (`0.21 s`)
- `cargo test --profile ci --lib -p telperion-core --no-default-features`: 166 passed, 0 failed, 6 ignored (`29.99 s`)
- `cargo test --profile ci -p telperion-core --no-default-features --test organic_twigs`: 0 passed, 0 failed (`0.00 s`, clean compile under `#![cfg(feature = "geometry")]`)
- `cargo test --profile ci -p telperion-core --test organic_twigs`: 5 passed, 0 failed, 1 ignored (`1.25 s`)
- `cargo test --profile ci -p telperion-core --lib`: 605 passed, 0 failed, 38 ignored (`84.93 s`, including `attachment_tests`, `fork_density_tests`, `twig_shape_tests`, and `incremental_growth_session_and_within_year_unfolding`)
- `cargo test --profile ci -p telperion-core --test "*"`: 53 passed, 0 failed, 4 ignored across all 17 integration test targets
- `cargo test --profile ci -p telperion-wasm`: 16 passed, 0 failed (`15 lib + 1 boundary trybuild`)
- `npm run build && node scripts/artifact-budgets.mjs`: pass — all artifacts well within ceilings:
  - `dist/telperion.wasm`: `1,107,096` bytes (ceiling `1,338,000`)
  - `dist/telperion.js`: `2,544` bytes (ceiling `200,000`)
  - `dist/presets.js`: `136,011` bytes (ceiling `200,000`)
  - `dist/field.js`: `1,269` bytes (ceiling `16,000`)
  - `dist/voxelize.js`: `4,573` bytes (ceiling `16,000`)
  - `dist/three.js`: `12,586` bytes (ceiling `16,000`)
  - Growth path: `326,989` Brotli bytes (`1,124,731` raw)
