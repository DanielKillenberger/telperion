# Recovering the twig and leaf join, 31 Dec 2026

The isolated candidate f05753976 on 97e2694e3 keeps 0.8.0's changes to cut twigs. Its source is the first-parent delta from 81c67123f to f0ca6327f, with the renderer from e95bd9663 and the crowded-leaf delta from 4b0a26a72 to 1b0fb360b. The changelog and evidence omit sibling work. The candidate keeps the existing oak and pine contracts recorded in `an-oak-s-cut-faces-are-counted-together` and `a-pine-s-sun-test-asks-the-mean-of-its-trees`.

| PR | Head | Tests run | Scope |
| --- | --- | --- | --- |
| #594 | e95bd9663 | 52796901568 failed | Joint placement and scars |
| #600 | cc17c933a | 52794315828 passed | Whole leaves and carry |
| #615 | db5024cef | 52855700541 passed | Separate colliders and split cut test |
| #618 | d9ff106a6 | 52852554670 passed | Separate twig widths |
| #607 | 99e4a0784 | 52852871550 passed | Includes #618, separate growth change |

333880def joined #594 and #600 with #612. 505b22e0d includes the oak test, #614, #616, opposite pairs and the wood boundary fix. 9d92e07d2 and 4f948b2b4 both contain 505b22e0d. Keep the former's light changes separate and the latter's older-wood work with its own #613 dependency. bce9d19fd adds only seven files to 505b22e0d and predates the 0.8.0 join. The same seven changes follow #615 in 1b0fb360b. In 68085a937 the next joins add #618 (fcbae1899), #607 (565bb83d9) and lighting. Against 1b0fb360b the isolated core differs only in colliders and the split test in stub_leaf_tests.rs.

## Why the starts failed

GitHub's render job at #594 failed only `every_shipped_reading_fits_its_start` (884 passed, 1 failed, 54 skipped). The isolated candidate failed the same test at shipped.rs:44. The older reading for American witch hazel carried `[0.025,[0.0032,0.06,true]]` for internodeLength. The tree still uses 0.025 m but the scale now reads `[0.025,[0.0032,0.08,true]]`. Teak's joint spacing rose from 0.008 to 0.08 m. The maker computes one sweep scale over the whole collection in `sweep::rows_of`, so every reading needs renewal.

## Checks on the isolated code

- Generation limit guard and render compile-size and shader validation guards passed, three tests each. Each has one ignored helper.
- Eleven core tests passed across `foliage_pack::seat::tests`, `borne_tests` and `turn_tests`.
- All four `npm run check:pins` checks passed with the locked dependencies installed. No pin was rewritten.
- For integration, keep the joint spacing paragraph in README and combine the leaf and joint Unreleased sections with #615's collider section. Recheck fitting on the actual join. Engine freshness at release needs a separate check because the generator digest includes all core sources.

## Renewed measurements

I copied all 11 page tree documents to a private `_starts` directory as `.family.json` files. With the candidate's tune binary and four threads, `bash scripts/tree-maker.sh --learn --ship apps/studio/maker/starts` reused the private cache after interruption and reported 20 learnt and 20 shipped. The 11 page tree files remained byte-identical to f05753976. All 20 readings name engine `c9ec88188a29eaef`. All 20 numbered gallery entries rendered. The first trunk close-up places the trunk at the edge, and a leaf obscures most of the last foliage close-up. I kept the maker's own framing.

`cargo test --profile ci -p telperion-tune --test shipped -- --include-ignored` passed both the unchanged fitting test and the engine freshness test. The full drawing gate, browser proof, integrated CI and independent QA are still outstanding.

## Draft on 4e58f49fc

43aa5d902 and 20eedb80f keep the code and starts from 0cb4c00f3. Git showed no differences in crates, src, the starts, Cargo.toml or Cargo.lock. The existing binaries in this checkout passed the same 11 foliage tests, both guard groups (three each) and both shipped tests again. Pin checks above apply to identical generated tables.

The only conflicts were README and CHANGELOG. The new README keeps its examples exactly (compared with `examples` from scripts/readme.mjs), links to docs/generator.md and changes 8,974 to **8,600**. Measured with the candidate Wasm using the README's Oregon white oak, age 17, seed 3, surface and foliage enabled, reading `output.foliage.leaves.length / 3`. PRESETS has 11 entries. All seven scripts/readme.test.mjs tests passed. The local links, gallery hashes and figures check passed, with external requests stubbed. No release checks, example images, workflows or old guide sections were restored. Both Unreleased accounts survive.

A future integration with dd033591e needs reconciliation in grow/trim.rs. Keep the collider notes if #615 joins. No #615, #618 or #607 change is in this draft. Live browser and drawing proof and Opus QA remain pending on the combined head.
