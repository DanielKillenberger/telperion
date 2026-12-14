# Result — organic-sympodial-twigs

14 Dec 2026. Base `d834c2460` (`origin/master`, post PR #235 & #236), built and measured on branch `feat/organic-sympodial-twigs` in a dedicated worktree with its own `target/`.

## Summary

- **R1 (`crates/telperion-core/src/pipeline/grow/twigs.rs`).** Replaced the fixed `0.36 m` wire-segment step length and hardcoded `clamp(2, 4)` ceiling with adaptive trait-driven stepping (`step_length = 0.175 + 0.075 * reach_extra + 0.155 * evergreen`), exact-sum botanical acropetal internode shortening (`acropetal = 0.48 * (1 - evergreen)` on `>= 3`-step primaries, `0.28 * (1 - evergreen)` on 2-step primaries, and `0.26 * (1 - evergreen)` on multi-step secondary sub-twigs), and continuous `ShootMotion` steering (coherent lateral arch + eye-level vertical S-wave undulation, alternating/spiral sympodial zig-zag around a separate curving spine, sunlit `sky_deficit`-bounded phototropic tip lift, silky undulating catenary droop, unilateral fork recoil, natural fork departure angle variation with conserved expected fork density, and progressive shoot-to-bud taper). Deciduous secondary sub-twigs (`>= 0.16 m`) now curve across `>= 2` internodes instead of poking out as 1-segment straight needles. Coarse LOD (`floor = 0.014`, `COARSE_COLLAPSE_REACH = 0.36 m`) stays 100% unchanged (+0.0% curve points across all six species). Zero species branches, zero new catalogue parameters, zero wire changes.
- **R2 (`crates/telperion-core/tests/organic_twigs.rs`).** Added 4 cross-species regression tests (plus 1 ignored quantitative report helper) covering organic primary curvature & multi-segment secondary sub-twigs, exact `< 0.5 mm` twig/leaf spatial contact at both full (`floor = 0.0`) and coarse (`floor = 0.014`) detail, bounded wood geometry footprint, and bit-exact determinism across Japanese Maple, Oregon White Oak, Silver Birch, European Beech, Weeping Willow, and Norway Spruce. Also updated `attachment_tests.rs` line 340 from a hardcoded `0.01` to a 1-ULP `f32` quantization tolerance (`coarse * f64::from(f32::EPSILON) + 0.01`) on `Instances::source_prefix`.
- **R3 (Local RTX 3080 Visual Proof).** Rendered and directly inspected all 20 matched full-resolution (`1024×1024`, `seed = 42`, Studio Daylight, `--no-figure`) before (`d834c2460`) and after stills (`whole`, `bare`, `closeup-bare`, `closeup-whole`) across Japanese Maple, Oregon White Oak, Silver Birch, European Beech, and Weeping Willow. Full-resolution PNGs are stored under `/tmp/telperion-gallery/organic-sympodial-twigs/{before,after}/`, and compact JPEG before/after comparison sheets are committed beside this summary:
  - [`closeup-bare-before-after.jpg`](./closeup-bare-before-after.jpg)
  - [`closeup-whole-before-after.jpg`](./closeup-whole-before-after.jpg)
  - [`whole-tree-after-sheet.jpg`](./whole-tree-after-sheet.jpg)

## Before and after — six-species quantitative metrics (`age = 40`, `seed = 42`)

Measured via `cargo test --profile ci -p telperion-core --test organic_twigs report_six_species_organic_twig_metrics -- --ignored --nocapture` (build time = median of 5 runs; "Whole" frames the tree at `1.0×` distance, "Close" at `0.25×` distance).

| Metric (Before `d834c2460` → After) | Japanese Maple | Oregon White Oak | Silver Birch | European Beech | Weeping Willow | Norway Spruce |
|---|---:|---:|---:|---:|---:|---:|
| Median mid-shoot bow ratio (`p50`) | `0.0467 → 0.1246` (**2.67×**) | `0.0386 → 0.1076` (**2.79×**) | `0.1228 → 0.1401` (+14.1%) | `0.0321 → 0.0809` (**2.52×**) | `0.1465 → 0.1826` (+24.6%) | `0.0663 → 0.0751` (+13.3%) |
| `p90` mid-shoot bow ratio | `0.0812 → 0.2134` (**2.63×**) | `0.0701 → 0.1571` (**2.24×**) | `0.1885 → 0.2136` (+13.3%) | `0.0603 → 0.1333` (**2.21×**) | `0.2542 → 0.2687` (+5.7%) | `0.1158 → 0.1209` (+4.4%) |
| Median tortuosity (`path / chord`) | `1.0479 → 1.1234` | `1.0649 → 1.1148` | `1.0950 → 1.1183` | `1.0615 → 1.1060` | `1.0902 → 1.1453` | `1.0462 → 1.0518` |
| `p90` tortuosity | `1.1197 → 1.2319` | `1.1985 → 1.2487` | `1.2100 → 1.2473` | `1.1870 → 1.2284` | `1.3010 → 1.3785` | `1.1869 → 1.1956` |
| Max joint turn (`<= 18.0°`) | `18.0° → 18.0°` | `17.9° → 18.0°` | `18.0° → 18.0°` | `17.4° → 18.0°` | `18.0° → 18.0°` | `18.0° → 18.0°` |
| Max cubic eighth turn (`<= 18.0°`) | `5.9°` | `5.9°` | `5.9°` | `5.9°` | `5.9°` | `4.6°` |
| Curve points (full, `floor = 0`) | `29,122 → 51,556` | `21,010 → 36,600` | `46,904 → 83,037` | `57,213 → 100,986` | `30,515 → 43,899` | `129,893 → 137,152` (+5.6%) |
| Curve points (coarse, `floor = 0.014`) | `9,219 → 9,219` (**0.0%**) | `5,994 → 5,994` (**0.0%**) | `10,147 → 10,147` (**0.0%**) | `15,786 → 15,786` (**0.0%**) | `9,439 → 9,439` (**0.0%**) | `30,978 → 30,978` (**0.0%**) |
| Curve runs (full) | `12,550 → 12,042` (−4.0%) | `9,496 → 8,688` (−8.5%) | `15,622 → 24,523` | `25,958 → 23,393` (−9.9%) | `8,879 → 10,432` | `59,654 → 60,662` (+1.7%) |
| Whole-tree wood triangles | `135,640 → 242,028` | `82,076 → 162,396` | `160,384 → 287,028` | `177,228 → 414,812` | `166,020 → 218,336` | `332,496 → 369,996` (+11.3%) |
| Whole-tree wood vertices | `121,892 → 200,912` | `80,231 → 138,128` | `161,315 → 283,096` | `197,220 → 368,003` | `135,348 → 179,925` | `417,637 → 448,783` (+7.5%) |
| Close-up wood triangles (`0.25×`) | `589,288 → 890,076` | `240,240 → 342,568` | `307,184 → 433,888` | `573,988 → 951,864` | `866,908 → 971,124` | `557,560 → 601,944` (+8.0%) |
| Build time (median of 5) | `0.060 → 0.079 s` | `0.059 → 0.050 s` | `0.066 → 0.088 s` | `0.105 → 0.121 s` | `0.066 → 0.072 s` | `0.161 → 0.158 s` |

## Visual inspection notes (RTX 3080, 1024×1024, 4× MSAA)

Every rendered before/after PNG across all 5 species (20 after stills + 20 before stills + 3 contact sheets) was inspected directly:

- **Japanese Maple:** Baseline close-ups showed bristly straight horizontal needle rods across the upper shelves. After the change, both bare and foliated crowns read as fine, airy, gently arching and zig-zagging living Japanese Maple brushwork with all crimson leaves cleanly seated along curved shoots.
- **Oregon White Oak:** Baseline close-ups showed stiff 2-segment wire Vs and 1-segment straight coat-hanger forks against the sky. After the change, primary and secondary twigs display authentic gnarled oak sympodial inflections and upward-reaching tips with zero floating oak leaves.
- **Silver Birch:** Graceful catenary arches sweep smoothly downward into fine, softly waving pendulous tips with zero polygonal corners (`max_joint = 18.0°`, `max_eighth = 5.9°`).
- **European Beech:** Baseline flat horizontal wire-skewer shelves now read as crisp winter beech sympodial branchlets with naturally curved Y-forks and fuller layered green foliage in `Whole` view.
- **Weeping Willow:** Plumb-line vertical hanging wires now sway into silky, gently undulating drooping curtains with every willow leaf spray anchored on the curved stem.

## `generation_digest` (`DIGEST_SEEDS=42`)

```json
{"fieldOnly":{"field":"4068f5b42eabca4b","leaves":"669b18c6d2d9c95b","plan":"54b9b2c8e7dd249e"},"mesh":"d2d8bd9e28a7cc12","pipeline":{"element":"203faaecc370af15","field":"4068f5b42eabca4b","leaves":"1e60542403506ffd","plan":"54b9b2c8e7dd249e","structure":"fd5c1eddf93d9b0d","tree":"16927bf9f3f35f9d","wood":"13cc06ed1152b53d"},"preset":"japanese-maple","seed":42}
{"fieldOnly":{"field":"e5ced9fb4997fd17","leaves":"669b18c6d2d9c95b","plan":"4a5beb5caa0ec05f"},"mesh":"3bfdb4a7d5451782","pipeline":{"element":"945ecfc269e49590","field":"e5ced9fb4997fd17","leaves":"0e1a7e6c487e3839","plan":"4a5beb5caa0ec05f","structure":"02ada74b90067700","tree":"b2070fffe33e2364","wood":"4347d023b8d76d99"},"preset":"oregon-white-oak","seed":42}
{"fieldOnly":{"field":"f1d6e41473c24912","leaves":"669b18c6d2d9c95b","plan":"ce4a40b180e44a51"},"mesh":"540f935e669e590d","pipeline":{"element":"73ac0b1271143b07","field":"f1d6e41473c24912","leaves":"9628f11882e4fc20","plan":"ce4a40b180e44a51","structure":"dccc78d0c7bc666a","tree":"c841bc389a2d4c3a","wood":"8f92db21e927e2d9"},"preset":"silver-birch","seed":42}
{"fieldOnly":{"field":"c472e2b609e00b3b","leaves":"669b18c6d2d9c95b","plan":"c091e43f5e8f2913"},"mesh":"f7fabdb9c426fd90","pipeline":{"element":"7bf1bf0f5792b5b1","field":"c472e2b609e00b3b","leaves":"c0aecf1bd7707e7a","plan":"c091e43f5e8f2913","structure":"cb943aa90c1326c6","tree":"0d42c1f675d6251b","wood":"7c815b0e3183d3a2"},"preset":"european-beech","seed":42}
{"fieldOnly":{"field":"76e011ae1a1f619d","leaves":"669b18c6d2d9c95b","plan":"2742f2b300122e94"},"mesh":"832deedf3a05cd39","pipeline":{"element":"b6295525bea695f2","field":"76e011ae1a1f619d","leaves":"dabf37fa8c343e9a","plan":"2742f2b300122e94","structure":"2f5f8532e97f6a20","tree":"a3cc3bf395d02e58","wood":"37545ee413393b7c"},"preset":"weeping-willow","seed":42}
{"fieldOnly":{"field":"4a7ff93d7c7d7d33","leaves":"669b18c6d2d9c95b","plan":"7028b3c26ed85117"},"mesh":"258245060947b709","pipeline":{"element":"a135b818ba6cb724","field":"4a7ff93d7c7d7d33","leaves":"582ad62485c9cd5d","plan":"7028b3c26ed85117","structure":"c3cd2e30e9fb7c4a","tree":"178aed4df6d86ff7","wood":"6d57f9ae1a403745"},"preset":"norway-spruce","seed":42}
```

## Verification & Wasm Artifact Budgets

*(Populated on completion of the full verification run.)*
