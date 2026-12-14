# Result — organic-sympodial-twigs

14 Dec 2026. Base `d834c2460` (`origin/master`, post PR #235 & #236), built and verified on branch `feat/organic-sympodial-twigs-2` in a dedicated worktree with its own `target/`.

## Summary

- **R1 (`crates/telperion-core/src/pipeline/grow/twigs.rs`).** Replaced the fixed `0.36 m` wire-segment step length and hardcoded `clamp(2, 4)` ceiling with adaptive trait-driven stepping (`step_length = 0.175 + 0.075 * reach_extra + 0.155 * evergreen`), exact-sum botanical acropetal internode shortening (`acropetal = 0.40 * (1 - evergreen)` on `>= 3`-step primaries, `0.24 * (1 - evergreen)` on 2-step primaries and multi-step secondary sub-twigs), and continuous `ShootMotion` steering (coherent lateral arch + eye-level vertical S-wave undulation, alternating/spiral sympodial zig-zag around a separate curving spine, smoothly bounded `sky_deficit` phototropic tip lift via `d / (1 + 0.75 * d)`, silky undulating catenary droop, smooth `om / sqrt(1 + (om / 0.40)^2)` saturation on per-step organic perturbation so aligned random kicks never fold shoots into 80°–110° macro elbows, true opposite-side unilateral fork recoil via matching `cross(spine, +Z)` handedness, natural fork departure angle variation with conserved expected fork density, `BEND_MOST = 0.18` smooth C¹ cubic filleting, and progressive shoot-to-bud taper). Deciduous secondary sub-twigs (`>= 0.16 m`) curve across `>= 2` internodes instead of poking out as 1-segment straight needles. Coarse LOD (`floor = 0.014`, `COARSE_COLLAPSE_REACH = 0.36 m`) stays 100% unchanged (+0.0% curve points across all six species). Zero species branches, zero new catalogue parameters, zero wire changes.
- **R2 (`crates/telperion-core/tests/organic_twigs.rs`).** Added 4 cross-species regression tests (plus 1 ignored quantitative report helper) covering organic primary curvature & multi-segment secondary sub-twigs, exact `< 0.5 mm` twig/leaf spatial contact at both full (`floor = 0.0`) and coarse (`floor = 0.014`) detail, bounded wood geometry footprint, and bit-exact determinism across Japanese Maple, Oregon White Oak, Silver Birch, European Beech, Weeping Willow, and Norway Spruce. Also updated `attachment_tests.rs` line 340 from a hardcoded `0.01` to a 1-ULP `f32` quantization tolerance (`coarse * f64::from(f32::EPSILON) + 0.01`) on `Instances::source_prefix`.
- **R3 (Local RTX 3080 Visual Proof — Mid-Crown, Whole-Tree, and 1–1.5 m Macro).** Rendered and directly inspected all 24 matched full-resolution (`1024×1024`, `seed = 42`, Studio Daylight, `--no-figure`) before (`d834c2460`) and after stills (`whole`, `bare`, `closeup-bare`, `closeup-whole` across 5 species, plus true 1–1.5 m `macro-bare` and `macro-whole` on Japanese Maple and Oregon White Oak). Full-resolution PNGs are stored under `/tmp/telperion-gallery/organic-sympodial-twigs/{before,after}/`, and compact JPEG before/after comparison sheets are committed beside this summary:
  - [`macro-before-after.jpg`](./macro-before-after.jpg)
  - [`closeup-bare-before-after.jpg`](./closeup-bare-before-after.jpg)
  - [`closeup-whole-before-after.jpg`](./closeup-whole-before-after.jpg)
  - [`whole-tree-after-sheet.jpg`](./whole-tree-after-sheet.jpg)

## Before and after — six-species quantitative metrics (`age = 40`, `seed = 42`)

Measured via `cargo test --profile ci -p telperion-core --test organic_twigs report_six_species_organic_twig_metrics -- --ignored --nocapture` (build time = median of 5 runs; "Whole" frames the tree at `1.0×` distance, "Close" at `0.25×` distance).

| Metric (Before `d834c2460` → After) | Japanese Maple | Oregon White Oak | Silver Birch | European Beech | Weeping Willow | Norway Spruce |
|---|---:|---:|---:|---:|---:|---:|
| Median mid-shoot bow ratio (`p50`) | `0.0467 → 0.0878` (**1.88×**) | `0.0386 → 0.0728` (**1.89×**) | `0.1228 → 0.1286` (+4.7%) | `0.0321 → 0.0712` (**2.22×**) | `0.1465 → 0.1594` (+8.8%) | `0.0663 → 0.0708` (+6.8%) |
| `p90` mid-shoot bow ratio | `0.0812 → 0.1330` (**1.64×**) | `0.0701 → 0.1069` (**1.52×**) | `0.1885 → 0.1966` (+4.3%) | `0.0603 → 0.1050` (**1.74×**) | `0.2542 → 0.2578` (+1.4%) | `0.1158 → 0.1163` (+0.4%) |
| Median tortuosity (`path / chord`) | `1.0479 → 1.0726` | `1.0649 → 1.0844` | `1.0950 → 1.1054` | `1.0615 → 1.0780` | `1.0902 → 1.1060` | `1.0462 → 1.0483` |
| `p90` tortuosity | `1.1197 → 1.1471` | `1.1985 → 1.2152` | `1.2100 → 1.2175` | `1.1870 → 1.2015` | `1.3010 → 1.3155` | `1.1869 → 1.1891` |
| Max joint turn (`<= 18.0°`) | `18.0° → 18.0°` | `17.9° → 18.0°` | `18.0° → 18.0°` | `17.4° → 18.0°` | `18.0° → 18.0°` | `18.0° → 18.0°` |
| Max cubic eighth turn (`<= 18.0°`) | `5.1°` | `4.6°` | `5.8°` | `4.6°` | `5.9°` | `4.6°` |
| Curve points (full, `floor = 0`) | `29,122 → 45,881` | `21,010 → 34,283` | `46,904 → 81,716` | `57,213 → 95,776` | `30,515 → 42,196` | `129,893 → 137,145` (+5.6%) |
| Curve points (coarse, `floor = 0.014`) | `9,219 → 9,219` (**0.0%**) | `5,994 → 5,994` (**0.0%**) | `10,147 → 10,147` (**0.0%**) | `15,786 → 15,786` (**0.0%**) | `9,439 → 9,439` (**0.0%**) | `30,978 → 30,978` (**0.0%**) |
| Curve runs (full) | `12,550 → 13,033` | `9,496 → 10,603` | `15,622 → 30,281` | `25,958 → 29,290` | `8,879 → 13,366` | `59,654 → 63,000` (+5.6%) |
| Whole-tree wood triangles | `135,640 → 224,552` | `82,076 → 150,540` | `160,384 → 250,140` | `177,228 → 388,460` | `166,020 → 198,092` | `332,496 → 351,364` (+5.7%) |
| Whole-tree wood vertices | `121,892 → 190,559` | `80,231 → 135,029` | `161,315 → 272,749` | `197,220 → 365,963` | `135,348 → 173,223` | `417,637 → 441,826` (+5.8%) |
| Close-up wood triangles (`0.25×`) | `589,288 → 763,152` | `240,240 → 321,984` | `307,184 → 397,180` | `573,988 → 855,240` | `866,908 → 873,156` | `557,560 → 579,540` (+3.9%) |
| Build time (median of 5) | `0.060 → 0.087 s` | `0.059 → 0.057 s` | `0.066 → 0.106 s` | `0.105 → 0.143 s` | `0.066 → 0.079 s` | `0.161 → 0.178 s` |

## Visual inspection notes (RTX 3080, 1024×1024, 4× MSAA)

Every rendered before/after PNG across all 5 species (24 after stills + 24 before stills + 4 contact sheets, including true 1–1.5 m macro renders of Japanese Maple and Oregon White Oak) was inspected directly:

- **Japanese Maple (Macro + Mid-Crown + Whole):** Baseline macro and close-up stills showed bristly knitting-needle rods sticking straight out of the upper shelves. After the change — and after saturating per-step organic perturbation and bounding `sky_deficit` following 1 m macro inspection — individual shoots arch and inflect gracefully with zero 80°–110° elbows and every crimson leaf cleanly seated along curved shoots.
- **Oregon White Oak (Macro + Mid-Crown + Whole):** Baseline macro and close-up stills showed rigid straight sticks and coat-hanger forks against the sky. After the change, primary and secondary twigs display authentic gnarled oak sympodial curves and organic Y-forks at 1–1.5 m macro scale with zero straight wires, zero bent-wire kinks, and zero floating oak leaves.
- **Silver Birch:** Graceful catenary arches sweep smoothly downward into fine, softly waving pendulous tips with zero polygonal corners (`max_joint = 18.0°`, `max_eighth = 5.8°`).
- **European Beech:** Baseline flat horizontal wire-skewer shelves now read as crisp winter beech sympodial branchlets with naturally curved Y-forks and fuller layered green foliage in `Whole` view.
- **Weeping Willow:** Plumb-line vertical hanging wires now sway into silky, gently undulating drooping curtains with every willow leaf spray anchored on the curved stem.

## `generation_digest` (`DIGEST_SEEDS=42`)

```json
{"fieldOnly":{"field":"bcc53f2ad7f222fc","leaves":"669b18c6d2d9c95b","plan":"df739ad3b75b0f89"},"mesh":"360e3232d21285df","pipeline":{"element":"203faaecc370af15","field":"bcc53f2ad7f222fc","leaves":"bcca29fb1d8997f3","plan":"df739ad3b75b0f89","structure":"7a095f54fa091f9d","tree":"1c86c2e32e14b5c4","wood":"d271544efaf82ed5"},"preset":"japanese-maple","seed":42}
{"fieldOnly":{"field":"3b8608c18b9d46b7","leaves":"669b18c6d2d9c95b","plan":"489b6627a900b6f3"},"mesh":"a71273ecaf763034","pipeline":{"element":"945ecfc269e49590","field":"3b8608c18b9d46b7","leaves":"f317abb245eef78f","plan":"489b6627a900b6f3","structure":"bfaf0dee7c569932","tree":"6c0377fb5c8109a5","wood":"5eab70e403d4d0b8"},"preset":"oregon-white-oak","seed":42}
{"fieldOnly":{"field":"ad46c32c9b1fa6fb","leaves":"669b18c6d2d9c95b","plan":"bbe94d5b9d8f3352"},"mesh":"eedf196a329a41b5","pipeline":{"element":"73ac0b1271143b07","field":"ad46c32c9b1fa6fb","leaves":"c9ac2cd829725c7a","plan":"bbe94d5b9d8f3352","structure":"76cc7ea3f8f8626d","tree":"1ea858a997143089","wood":"bdffa953658d7ea5"},"preset":"silver-birch","seed":42}
{"fieldOnly":{"field":"8f1a60cd14acfb0f","leaves":"669b18c6d2d9c95b","plan":"a0e04dc7b654c7bc"},"mesh":"2317b89a63fc479d","pipeline":{"element":"7bf1bf0f5792b5b1","field":"8f1a60cd14acfb0f","leaves":"87b203ea4f90c2eb","plan":"a0e04dc7b654c7bc","structure":"f67eaefeb8a9d8d0","tree":"042d442883c5c3e9","wood":"73646f0b9cb02532"},"preset":"european-beech","seed":42}
{"fieldOnly":{"field":"95e65fde47dc573c","leaves":"669b18c6d2d9c95b","plan":"cac3a13ce7c39fda"},"mesh":"52fd6c8961ed9418","pipeline":{"element":"b6295525bea695f2","field":"95e65fde47dc573c","leaves":"f7fda71963c9d181","plan":"cac3a13ce7c39fda","structure":"0f90778a11260c36","tree":"d9bb91c77d936b8a","wood":"26e5415feedab069"},"preset":"weeping-willow","seed":42}
{"fieldOnly":{"field":"a3c7f1abf8a1e568","leaves":"669b18c6d2d9c95b","plan":"919fd94bb1c1859d"},"mesh":"1fed60233b68276c","pipeline":{"element":"a135b818ba6cb724","field":"a3c7f1abf8a1e568","leaves":"f8064c12b3c9215f","plan":"919fd94bb1c1859d","structure":"89e0b122e3302afc","tree":"346ab6933b2dd9f8","wood":"7770a1572963f264"},"preset":"norway-spruce","seed":42}
```

## Verification & Wasm Artifact Budgets

All local checks passed cleanly on the final tree (`14 Dec 2026`):

- `cargo fmt --all --check` — pass
- `cargo test --profile ci -p telperion-core --test generation_limit_guard` — 2 passed, 0 failed, 1 ignored
- `cargo test --profile ci -p telperion-render --lib compile_size` — 2 passed, 0 failed, 1 ignored
- `cargo test --profile ci --lib -p telperion-core --no-default-features` — 165 passed, 0 failed, 6 ignored
- `cargo test --profile ci -p telperion-core --test organic_twigs` — 4 passed, 0 failed, 1 ignored
- `cargo test --profile ci -p telperion-core --lib` — 604 passed, 0 failed, 38 ignored (includes `attachment_tests`, `twig_shape_tests`, `incremental_growth_session_and_within_year_unfolding`)
- `cargo test --profile ci -p telperion-core --test "*"` — all integration test targets passed, 0 failed (`capability`, `catalogue_identity`, `envelope_profile`, `foundation`, `generation_limit_guard`, `ground_reach`, `material_detail`, `native_entry`, `organic_twigs`, `parameter_reference`, `preset_values`, `profile_distance`, `space_stems`, `walk_ends`, `walk_rachis`)
- `cargo test --profile ci -p telperion-wasm` — 15 unit + 1 boundary (`trybuild`) passed, 0 failed
- `npm run build && node scripts/artifact-budgets.mjs` — pass:
  - `dist/telperion.wasm`: `1,107,083` bytes (ceiling `1,338,000`)
  - `dist/telperion.js`: `2,544` bytes (ceiling `200,000`)
  - `dist/presets.js`: `136,011` bytes (ceiling `200,000`)
  - `dist/field.js`: `1,269` bytes (ceiling `16,000`)
  - `dist/voxelize.js`: `4,573` bytes (ceiling `16,000`)
  - `dist/three.js`: `12,586` bytes (ceiling `16,000`)
  - Growth path: `327,115` Brotli bytes (`1,124,718` raw)
